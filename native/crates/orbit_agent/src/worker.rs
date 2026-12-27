use crate::gateway::ProviderSignal;
use crate::{
    AgentMode, AgentSessionDriver, AgentSessionId, ApprovalId, NativeBufferCoordinator,
    RuntimeCommand, RuntimeCommandResult, RuntimeError, RuntimeEvent, RuntimeReadModel,
    ToolRequest,
};
use orbit_store::OrbitStore;
use std::collections::VecDeque;
use std::fmt;
use std::path::Path;
use std::sync::{
    Arc, Condvar, Mutex,
    mpsc::{self, Receiver, SyncSender, TrySendError},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
pub(crate) fn read_orbit_grant(target: &str) -> Option<String> {
    use windows::Win32::Security::Credentials::{
        CRED_MAX_CREDENTIAL_BLOB_SIZE, CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW,
    };
    use windows::core::PCWSTR;

    struct Credential(std::ptr::NonNull<CREDENTIALW>);

    impl Drop for Credential {
        fn drop(&mut self) {
            unsafe { CredFree(self.0.as_ptr().cast()) };
        }
    }

    if target.trim().is_empty() || target.contains('\0') {
        return None;
    }
    let target: Vec<u16> = target.encode_utf16().chain([0]).collect();
    let mut raw = std::ptr::null_mut();
    unsafe {
        CredReadW(
            PCWSTR::from_raw(target.as_ptr()),
            CRED_TYPE_GENERIC,
            None,
            &mut raw,
        )
    }
    .ok()?;
    let credential = Credential(std::ptr::NonNull::new(raw)?);
    let entry = unsafe { credential.0.as_ref() };
    let size = entry.CredentialBlobSize;
    if size == 0 || size > CRED_MAX_CREDENTIAL_BLOB_SIZE || entry.CredentialBlob.is_null() {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(entry.CredentialBlob, size as usize) };
    let json = std::str::from_utf8(bytes).ok()?;
    let grant = serde_json::from_str::<serde_json::Value>(json).ok()?;
    (!grant.as_object()?.is_empty()).then(|| json.to_owned())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeWorkerConfig {
    pub command_capacity: usize,
    pub event_capacity: usize,
}

impl RuntimeWorkerConfig {
    pub const fn new(command_capacity: usize, event_capacity: usize) -> Self {
        Self {
            command_capacity,
            event_capacity,
        }
    }
}

impl Default for RuntimeWorkerConfig {
    fn default() -> Self {
        Self::new(64, 256)
    }
}

#[derive(Debug)]
pub enum RuntimeWorkerError {
    InvalidCapacity,
    QueueFull,
    Closed,
    ResponseDropped,
    EventQueuePoisoned,
    Command(RuntimeError),
    Protocol(String),
}

impl fmt::Display for RuntimeWorkerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCapacity => {
                formatter.write_str("runtime worker capacity must be positive")
            }
            Self::QueueFull => formatter.write_str("runtime worker command queue is full"),
            Self::Closed => formatter.write_str("runtime worker is closed"),
            Self::ResponseDropped => formatter.write_str("runtime worker response was dropped"),
            Self::EventQueuePoisoned => {
                formatter.write_str("runtime worker event queue is poisoned")
            }
            Self::Command(error) => write!(formatter, "runtime command failed: {error}"),
            Self::Protocol(message) => {
                write!(formatter, "runtime worker protocol error: {message}")
            }
        }
    }
}

impl std::error::Error for RuntimeWorkerError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeEventBatch {
    pub events: Vec<RuntimeEvent>,
    pub snapshot_required: bool,
}

impl RuntimeEventBatch {
    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && !self.snapshot_required
    }
}

pub struct RuntimeCommandTicket {
    receiver: Receiver<Result<RuntimeCommandResult, RuntimeError>>,
}

impl RuntimeCommandTicket {
    pub fn wait(self) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.receiver
            .recv()
            .map_err(|_| RuntimeWorkerError::ResponseDropped)?
            .map_err(RuntimeWorkerError::command)
    }

    pub fn wait_result(
        self,
    ) -> Result<Result<RuntimeCommandResult, RuntimeError>, RuntimeWorkerError> {
        self.receiver
            .recv()
            .map_err(|_| RuntimeWorkerError::ResponseDropped)
    }
}

impl fmt::Debug for RuntimeCommandTicket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RuntimeCommandTicket(..)")
    }
}

impl RuntimeWorkerError {
    fn command(error: RuntimeError) -> Self {
        Self::Command(error)
    }
}

impl RuntimeWorkerError {
    fn from_try_send<T>(error: TrySendError<T>) -> Self {
        match error {
            TrySendError::Full(_) => Self::QueueFull,
            TrySendError::Disconnected(_) => Self::Closed,
        }
    }
}

#[derive(Clone)]
pub struct RuntimeClient {
    provider_manager: Option<Arc<crate::onboarding::ProviderManager>>,
    ui_command: Arc<Mutex<()>>,
    sender: SyncSender<WorkerMessage>,
    events: Arc<EventBuffer>,
}

impl fmt::Debug for RuntimeClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RuntimeClient(..)")
    }
}

impl RuntimeClient {
    pub fn submit(
        &self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandTicket, RuntimeWorkerError> {
        let (response_sender, response_receiver) = mpsc::sync_channel(1);
        self.sender
            .try_send(WorkerMessage::Execute {
                command,
                response: response_sender,
            })
            .map_err(RuntimeWorkerError::from_try_send)?;
        Ok(RuntimeCommandTicket {
            receiver: response_receiver,
        })
    }

    pub fn execute(
        &self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        match self.submit(command)?.wait_result()? {
            Ok(result) => Ok(result),
            Err(error) => Err(RuntimeWorkerError::command(error)),
        }
    }

    pub fn drain_events(&self, limit: usize) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.events.drain(limit)
    }

    pub fn wait_for_events(
        &self,
        timeout: Duration,
    ) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.events.wait_for_events(timeout)
    }

    pub fn inspect(&self) -> Result<RuntimeReadModel, RuntimeWorkerError> {
        match self.execute(RuntimeCommand::Inspect)? {
            RuntimeCommandResult::Inspection { read_model } => Ok(read_model),
            _ => Err(RuntimeWorkerError::Protocol(
                "inspect returned an unexpected result".to_owned(),
            )),
        }
    }

    pub fn create_session(&self, mode: AgentMode) -> Result<AgentSessionId, RuntimeWorkerError> {
        match self.execute(RuntimeCommand::CreateSession { mode })? {
            RuntimeCommandResult::SessionCreated { session_id } => Ok(session_id),
            _ => Err(RuntimeWorkerError::Protocol(
                "create session returned an unexpected result".to_owned(),
            )),
        }
    }

    pub fn submit_prompt(
        &self,
        session_id: Option<AgentSessionId>,
        prompt: String,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.execute(RuntimeCommand::SubmitPrompt {
            session_id,
            prompt,
            now_ms,
        })
    }

    pub fn set_mode(
        &self,
        session_id: AgentSessionId,
        mode: AgentMode,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.execute(RuntimeCommand::SetMode { session_id, mode })
    }

    pub fn cancel(&self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.execute(RuntimeCommand::RequestCancellation { now_ms })
    }

    pub fn approve(
        &self,
        request: ToolRequest,
        approval_id: ApprovalId,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.execute(RuntimeCommand::ApproveAction {
            request,
            approval_id,
            expires_at_ms,
            now_ms,
        })
    }
}

pub struct CliRuntimeClient {
    client: RuntimeClient,
}

pub struct GpuiRuntimeClient {
    client: RuntimeClient,
}

impl Clone for GpuiRuntimeClient {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
        }
    }
}

impl fmt::Debug for GpuiRuntimeClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("GpuiRuntimeClient(..)")
    }
}

impl GpuiRuntimeClient {
    pub fn provider_manager(&self) -> Option<Arc<crate::onboarding::ProviderManager>> {
        self.client.provider_manager.clone()
    }

    pub async fn next_events(&self) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        std::future::poll_fn(|cx| {
            self.client.events.ui_waker.register(cx.waker());
            match self.drain_events(usize::MAX) {
                Ok(batch) if batch.is_empty() => std::task::Poll::Pending,
                result => std::task::Poll::Ready(result),
            }
        })
        .await
    }

    pub fn new(client: RuntimeClient) -> Self {
        Self { client }
    }

    pub fn command(
        &self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandTicket, RuntimeWorkerError> {
        self.client.submit(command)
    }

    pub fn execute(
        &self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        let _guard = self
            .client
            .ui_command
            .try_lock()
            .map_err(|_| RuntimeWorkerError::QueueFull)?;
        self.client.execute(command)
    }

    pub fn inspect(&self) -> Result<RuntimeReadModel, RuntimeWorkerError> {
        let _guard = self
            .client
            .ui_command
            .try_lock()
            .map_err(|_| RuntimeWorkerError::QueueFull)?;
        self.client.inspect()
    }

    pub fn events(&self, timeout: Duration) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.client.wait_for_events(timeout)
    }

    pub fn drain_events(&self, limit: usize) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.client.drain_events(limit)
    }
}

impl Clone for CliRuntimeClient {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
        }
    }
}

impl fmt::Debug for CliRuntimeClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CliRuntimeClient(..)")
    }
}

impl CliRuntimeClient {
    pub fn provider_manager(&self) -> Option<Arc<crate::onboarding::ProviderManager>> {
        self.client.provider_manager.clone()
    }

    pub fn cancel_session(
        &self,
        session_id: AgentSessionId,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        let (request_id, _) = self
            .inspect()?
            .sessions
            .iter()
            .find(|session| session.id == session_id)
            .and_then(|session| session.latest_request)
            .ok_or(RuntimeWorkerError::Command(RuntimeError::NoEligibleTask))?;
        self.client.execute(RuntimeCommand::CancelSessionRequest {
            session_id,
            request_id,
            now_ms,
        })
    }

    pub fn new(client: RuntimeClient) -> Self {
        Self { client }
    }

    pub fn create_session(&self, mode: AgentMode) -> Result<AgentSessionId, RuntimeWorkerError> {
        self.client.create_session(mode)
    }

    pub fn submit_prompt(
        &self,
        session_id: Option<AgentSessionId>,
        prompt: String,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client.submit_prompt(session_id, prompt, now_ms)
    }

    pub fn set_mode(
        &self,
        session_id: AgentSessionId,
        mode: AgentMode,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client.set_mode(session_id, mode)
    }

    pub fn configure_skill_roots(
        &self,
        roots: Vec<std::path::PathBuf>,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client
            .execute(RuntimeCommand::ConfigureSkillRoots { roots })
    }

    pub fn activate_skill(
        &self,
        identity: String,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client
            .execute(RuntimeCommand::ActivateSkill { identity })
    }

    pub fn inspect(&self) -> Result<RuntimeReadModel, RuntimeWorkerError> {
        self.client.inspect()
    }

    pub fn cancel(&self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client.cancel(now_ms)
    }

    pub fn approve(
        &self,
        request: ToolRequest,
        approval_id: ApprovalId,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeWorkerError> {
        self.client
            .approve(request, approval_id, expires_at_ms, now_ms)
    }

    pub fn events(&self, timeout: Duration) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.client.wait_for_events(timeout)
    }

    pub fn drain_events(&self, limit: usize) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        self.client.drain_events(limit)
    }

    pub fn command(
        &self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandTicket, RuntimeWorkerError> {
        self.client.submit(command)
    }
}

pub struct AgentRuntimeWorker {
    client: RuntimeClient,
    sender: Option<SyncSender<WorkerMessage>>,
    join: Option<JoinHandle<()>>,
}

impl fmt::Debug for AgentRuntimeWorker {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AgentRuntimeWorker(..)")
    }
}

impl AgentRuntimeWorker {
    pub fn start(
        driver: AgentSessionDriver,
        config: RuntimeWorkerConfig,
    ) -> Result<Self, RuntimeWorkerError> {
        if config.command_capacity == 0 || config.event_capacity == 0 {
            return Err(RuntimeWorkerError::InvalidCapacity);
        }
        let mut driver = driver;
        driver
            .acquire_runtime_ownership()
            .map_err(RuntimeWorkerError::command)?;
        let provider_manager = driver
            .store()
            .filter(|store| crate::providers::credential_profile(store.path()).is_some())
            .map(|store| Arc::new(crate::onboarding::ProviderManager::new(store.path())));
        let (sender, receiver) = mpsc::sync_channel(config.command_capacity);
        let provider_sender = sender.clone();
        driver.set_provider_event_sink(Arc::new(move |signal| {
            let _ = provider_sender.send(WorkerMessage::Provider(signal));
        }));
        let events = Arc::new(EventBuffer::new(config.event_capacity));
        let worker_events = Arc::clone(&events);
        let join = thread::Builder::new()
            .name("orbit-agent-runtime".to_owned())
            .spawn(move || run_worker(driver, receiver, worker_events))
            .map_err(|_| RuntimeWorkerError::Closed)?;
        let client = RuntimeClient {
            provider_manager,
            ui_command: Arc::new(Mutex::new(())),
            sender: sender.clone(),
            events,
        };
        Ok(Self {
            client,
            sender: Some(sender),
            join: Some(join),
        })
    }

    pub fn start_default(config: RuntimeWorkerConfig) -> Result<Self, RuntimeWorkerError> {
        AgentSessionDriver::new_default()
            .map_err(RuntimeWorkerError::command)
            .and_then(|driver| Self::start(driver, config))
    }

    pub fn start_default_with_store(
        store: Arc<OrbitStore>,
        config: RuntimeWorkerConfig,
    ) -> Result<Self, RuntimeWorkerError> {
        #[cfg(debug_assertions)]
        if std::env::var("ORBIT_OFFLINE_PROVIDER_FIXTURE").as_deref() == Ok("1") {
            let providers = crate::providers::disposable_providers(store.path())?;
            return Self::start_default_with_providers(store, config, providers);
        }
        #[cfg(windows)]
        if let Ok(name) = std::env::var("ORBIT_LIVE_PROVIDER")
            && crate::providers::credential_profile(store.path()).is_some()
        {
            let next = store
                .requests()
                .map_err(|e| RuntimeWorkerError::command(RuntimeError::Store(e)))?
                .into_iter()
                .map(|row| row.request_id)
                .max()
                .unwrap_or(0)
                .checked_add(1);
            let registration =
                next.and_then(|id| crate::providers::discover_verified(store.path(), &name, id));
            return Self::start_default_with_providers(store, config, registration);
        }
        Self::start_default_with_providers(store, config, std::iter::empty())
    }

    #[cfg(test)]
    pub(crate) fn start_default_with_provider_config(
        store: Arc<OrbitStore>,
        config: RuntimeWorkerConfig,
        client: Arc<dyn http_client::HttpClient>,
        providers: impl IntoIterator<
            Item = (
                orbit_models::ProviderId,
                String,
                Vec<orbit_models::ModelRecord>,
            ),
        >,
    ) -> Result<Self, RuntimeWorkerError> {
        if std::env::var_os("ORBIT_OFFLINE_PROVIDER_FIXTURE").is_some()
            || std::env::var("ORBIT_PROFILE_MODE").as_deref() == Ok("disposable")
            || std::env::var("ORBIT_REQUIRE_DISPOSABLE_PROFILE").as_deref() == Ok("1")
        {
            return Err(RuntimeWorkerError::Protocol(
                "Live providers disabled for isolated profiles".into(),
            ));
        }
        let registrations = providers
            .into_iter()
            .map(|(id, credential, models)| {
                crate::providers::configured_provider(id, client.clone(), credential, models)
                    .map_err(|error| RuntimeWorkerError::Protocol(error.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::start_default_with_providers(store, config, registrations)
    }

    pub fn start_default_with_providers(
        store: Arc<OrbitStore>,
        config: RuntimeWorkerConfig,
        providers: impl IntoIterator<
            Item = (
                Box<dyn crate::ProviderAdapter>,
                Vec<orbit_models::ModelRecord>,
            ),
        >,
    ) -> Result<Self, RuntimeWorkerError> {
        let providers: Vec<_> = providers.into_iter().collect();
        let mut seen = std::collections::BTreeSet::new();
        for (provider, models) in &providers {
            if !seen.insert(provider.provider()) {
                return Err(RuntimeWorkerError::Protocol(
                    "Duplicate provider configuration".into(),
                ));
            }
            crate::providers::validate_registration(provider.provider(), models)?;
        }
        let mut driver = AgentSessionDriver::new_default_with_store(store)
            .map_err(RuntimeWorkerError::command)?;
        for (provider, models) in providers {
            driver
                .register_provider(provider)
                .map_err(RuntimeWorkerError::command)?;
            for model in models {
                driver
                    .register_model(model)
                    .map_err(RuntimeWorkerError::command)?;
            }
        }
        Self::start(driver, config)
    }

    pub fn start_default_with_store_path(
        path: impl AsRef<Path>,
        config: RuntimeWorkerConfig,
    ) -> Result<Self, RuntimeWorkerError> {
        let store = Arc::new(
            OrbitStore::open(path)
                .map_err(|error| RuntimeWorkerError::command(RuntimeError::Store(error)))?,
        );
        Self::start_default_with_store(store, config)
    }

    pub fn client(&self) -> RuntimeClient {
        self.client.clone()
    }

    pub fn cli_client(&self) -> CliRuntimeClient {
        CliRuntimeClient::new(self.client())
    }

    pub fn gpui_client(&self) -> GpuiRuntimeClient {
        GpuiRuntimeClient::new(self.client())
    }

    pub fn configure_native_buffer_coordinator(
        &self,
        coordinator: Arc<dyn NativeBufferCoordinator>,
    ) -> Result<(), RuntimeWorkerError> {
        match self
            .client
            .execute(RuntimeCommand::ConfigureNativeBufferCoordinator { coordinator })?
        {
            RuntimeCommandResult::NativeBufferCoordinatorConfigured => Ok(()),
            _ => Err(RuntimeWorkerError::Protocol(
                "buffer coordinator registration returned an unexpected result".to_owned(),
            )),
        }
    }

    pub fn shutdown(&mut self) -> Result<RuntimeReadModel, RuntimeWorkerError> {
        let Some(sender) = self.sender.take() else {
            return Err(RuntimeWorkerError::Closed);
        };
        let (response_sender, response_receiver) = mpsc::sync_channel(1);
        sender
            .send(WorkerMessage::Shutdown {
                response: response_sender,
            })
            .map_err(|_| RuntimeWorkerError::Closed)?;
        let snapshot = response_receiver
            .recv()
            .map_err(|_| RuntimeWorkerError::ResponseDropped)?;
        if let Some(join) = self.join.take() {
            join.join().map_err(|_| RuntimeWorkerError::Closed)?;
        }
        Ok(snapshot)
    }
}

impl Drop for AgentRuntimeWorker {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

enum WorkerMessage {
    Execute {
        command: RuntimeCommand,
        response: SyncSender<Result<RuntimeCommandResult, RuntimeError>>,
    },
    Shutdown {
        response: SyncSender<RuntimeReadModel>,
    },
    Provider(ProviderSignal),
}

fn run_worker(
    mut driver: AgentSessionDriver,
    receiver: Receiver<WorkerMessage>,
    events: Arc<EventBuffer>,
) {
    while let Ok(message) = receiver.recv() {
        match message {
            WorkerMessage::Execute { command, response } => {
                let result = driver.execute(command);
                publish_driver_events(&mut driver, &events, result.as_ref().err());
                let _ = response.send(result);
            }
            WorkerMessage::Provider(ProviderSignal::Event(event)) => {
                let result = driver.execute(RuntimeCommand::AcceptStreamEvent { event });
                publish_driver_events(&mut driver, &events, result.as_ref().err());
            }
            WorkerMessage::Provider(ProviderSignal::Failure { error, .. }) => {
                events.push(RuntimeEvent::Error {
                    message: format!("provider stream failed: {error:?}"),
                });
            }
            WorkerMessage::Shutdown { response } => {
                if driver.read_model().task_queue.active_task.is_some() {
                    let _ =
                        driver.execute(RuntimeCommand::RequestCancellation { now_ms: now_ms() });
                    publish_driver_events(&mut driver, &events, None);
                    events.push(RuntimeEvent::Error {
                        message: "runtime shutdown left unresolved work cancellation-gated"
                            .to_owned(),
                    });
                }
                let _ = response.send(driver.read_model());
                break;
            }
        }
    }
}

fn publish_driver_events(
    driver: &mut AgentSessionDriver,
    events: &EventBuffer,
    error: Option<&RuntimeError>,
) {
    for event in driver.drain_events(usize::MAX) {
        events.push(event);
    }
    if let Some(error) = error {
        events.push(RuntimeEvent::Error {
            message: error.to_string(),
        });
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

struct EventBuffer {
    ui_waker: futures::task::AtomicWaker,
    state: Mutex<EventState>,
    wake: Condvar,
    capacity: usize,
}

struct EventState {
    events: VecDeque<RuntimeEvent>,
    snapshot_required: bool,
}

impl EventBuffer {
    fn new(capacity: usize) -> Self {
        Self {
            ui_waker: futures::task::AtomicWaker::new(),
            state: Mutex::new(EventState {
                events: VecDeque::new(),
                snapshot_required: false,
            }),
            wake: Condvar::new(),
            capacity,
        }
    }

    fn push(&self, mut event: RuntimeEvent) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if let RuntimeEvent::StreamDelta { request_id, bytes } = &mut event {
            if let Some(RuntimeEvent::StreamDelta {
                request_id: existing_request_id,
                bytes: existing_bytes,
            }) = state.events.iter_mut().rev().find(|queued| {
                matches!(
                    queued,
                    RuntimeEvent::StreamDelta {
                        request_id: queued_request_id,
                        ..
                    } if queued_request_id == request_id
                )
            }) {
                if existing_request_id == request_id {
                    *existing_bytes = existing_bytes.saturating_add(*bytes);
                    return;
                }
            }
        }
        let critical = is_critical(&event);
        loop {
            if state.events.len() < self.capacity {
                state.events.push_back(event);
                self.wake.notify_all();
                drop(state);
                self.ui_waker.wake();
                return;
            }
            if let Some(index) = state.events.iter().position(|queued| !is_critical(queued)) {
                state.events.remove(index);
                state.snapshot_required = true;
                continue;
            }
            if !critical {
                state.snapshot_required = true;
                return;
            }
            state = match self.wake.wait(state) {
                Ok(state) => state,
                Err(_) => return,
            };
        }
    }

    fn drain(&self, limit: usize) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| RuntimeWorkerError::EventQueuePoisoned)?;
        let count = limit.min(state.events.len());
        let events = state.events.drain(..count).collect();
        let snapshot_required = std::mem::take(&mut state.snapshot_required);
        self.wake.notify_all();
        Ok(RuntimeEventBatch {
            events,
            snapshot_required,
        })
    }

    fn wait_for_events(&self, timeout: Duration) -> Result<RuntimeEventBatch, RuntimeWorkerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| RuntimeWorkerError::EventQueuePoisoned)?;
        if state.events.is_empty() && !state.snapshot_required {
            let (next_state, _) = self
                .wake
                .wait_timeout(state, timeout)
                .map_err(|_| RuntimeWorkerError::EventQueuePoisoned)?;
            state = next_state;
        }
        let count = state.events.len();
        let events = state.events.drain(..count).collect();
        let snapshot_required = std::mem::take(&mut state.snapshot_required);
        self.wake.notify_all();
        Ok(RuntimeEventBatch {
            events,
            snapshot_required,
        })
    }
}

fn is_critical(event: &RuntimeEvent) -> bool {
    !matches!(
        event,
        RuntimeEvent::SessionUpdated { .. }
            | RuntimeEvent::TurnUpdated { .. }
            | RuntimeEvent::StreamDelta { .. }
            | RuntimeEvent::StreamText { .. }
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gateway::{
        ProviderAdapter, ProviderError, ProviderRequest, StreamEvent, StreamEventKind,
    };
    use orbit_models::{
        AccessState, Availability, Capability, CostClassification, EvidenceFreshness, ModelKey,
        ModelRecord, ProviderId, ProviderTerms, RequestId,
    };
    use orbit_tasks::TaskId;
    use std::collections::BTreeSet;

    struct TestProvider;

    impl ProviderAdapter for TestProvider {
        fn provider(&self) -> ProviderId {
            ProviderId::Groq
        }

        fn start(&mut self, _request: &ProviderRequest) -> Result<(), ProviderError> {
            Ok(())
        }

        fn cancel(&mut self, _attempt: orbit_models::AttemptId) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    pub(crate) fn verified_model() -> ModelRecord {
        ModelRecord {
            key: ModelKey::new(ProviderId::Groq, "worker-model").unwrap(),
            display_name: "Worker Model".to_owned(),
            capabilities: BTreeSet::from([Capability::Chat]),
            context_limit: Some(8_192),
            output_limit: Some(1_024),
            access: AccessState::Authorized,
            provider_terms: ProviderTerms::Allowed,
            availability: Availability::Available,
            cost: CostClassification::VerifiedFree,
            cost_freshness: EvidenceFreshness::Fresh,
            benchmark: None,
            metadata_freshness: EvidenceFreshness::Fresh,
            metadata_provenance: "synthetic-worker-test".to_owned(),
        }
    }

    #[test]
    fn worker_processes_commands_and_shuts_down_with_snapshot() {
        let mut worker = AgentRuntimeWorker::start_default(RuntimeWorkerConfig::new(4, 8)).unwrap();
        let client = worker.client();
        let session_id = client.create_session(AgentMode::Ask).unwrap();
        client
            .submit_prompt(Some(session_id), "inspect".to_owned(), 1)
            .unwrap();
        let snapshot = client.inspect().unwrap();
        assert_eq!(snapshot.selected_session, Some(session_id));
        assert_eq!(snapshot.sessions.len(), 1);
        let shutdown_snapshot = worker.shutdown().unwrap();
        assert_eq!(shutdown_snapshot.selected_session, Some(session_id));
        assert!(matches!(
            client.inspect(),
            Err(RuntimeWorkerError::Closed | RuntimeWorkerError::ResponseDropped)
        ));
    }

    #[test]
    fn workers_reject_duplicate_store_ownership_until_shutdown() {
        let path = std::env::temp_dir().join(format!(
            "orbit-worker-ownership-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
        let store = Arc::new(OrbitStore::open(&path).unwrap());
        let driver = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
        let mut first = AgentRuntimeWorker::start(driver, RuntimeWorkerConfig::default()).unwrap();
        assert!(crate::providers::credential_profile(&path).is_none());
        #[cfg(windows)]
        assert!(crate::providers::credential_reference(&path, "groq").is_none());
        assert!(first.gpui_client().provider_manager().is_none());
        assert!(first.cli_client().provider_manager().is_none());
        let second_driver = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
        assert!(matches!(
            AgentRuntimeWorker::start(second_driver, RuntimeWorkerConfig::default()),
            Err(RuntimeWorkerError::Command(RuntimeError::Store(
                orbit_store::StoreError::Ownership(_)
            )))
        ));
        first.shutdown().unwrap();
        let third_driver = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
        let mut third =
            AgentRuntimeWorker::start(third_driver, RuntimeWorkerConfig::default()).unwrap();
        third.shutdown().unwrap();
        drop(store);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn fixture_manager_is_shared_only_by_its_own_clients() {
        let mut worker = AgentRuntimeWorker::start_default(RuntimeWorkerConfig::default()).unwrap();
        let mut client = worker.client();
        client.provider_manager = Some(Arc::new(crate::onboarding::ProviderManager::fixture()));
        let gpui = GpuiRuntimeClient::new(client.clone())
            .provider_manager()
            .unwrap();
        let cli = CliRuntimeClient::new(client).provider_manager().unwrap();
        assert!(Arc::ptr_eq(&gpui, &cli));
        gpui.save("groq", "synthetic-test-only", false).unwrap();
        assert!(cli.configured("groq").unwrap());
        assert!(cli.discover("groq").is_ok());
        assert!(
            !crate::onboarding::ProviderManager::fixture()
                .configured("groq")
                .unwrap()
        );
        assert!(worker.client().inspect().unwrap().models.is_empty());
        worker.shutdown().unwrap();
    }

    #[test]
    fn concurrent_clients_share_one_authoritative_session_store() {
        let mut worker =
            AgentRuntimeWorker::start_default(RuntimeWorkerConfig::new(32, 64)).unwrap();
        assert!(worker.gpui_client().provider_manager().is_none());
        assert!(worker.cli_client().provider_manager().is_none());
        let client = worker.client();
        let mut threads = Vec::new();
        for _ in 0..8 {
            let client = client.clone();
            threads.push(std::thread::spawn(move || {
                client.create_session(AgentMode::Ask).unwrap()
            }));
        }
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(client.inspect().unwrap().sessions.len(), 8);
        worker.shutdown().unwrap();
    }

    #[test]
    fn critical_events_survive_presentation_overflow() {
        let events = EventBuffer::new(2);
        events.push(RuntimeEvent::StreamDelta {
            request_id: RequestId(1),
            bytes: 3,
        });
        events.push(RuntimeEvent::TaskUpdated {
            task_id: TaskId(1),
            state: orbit_tasks::TaskState::Running,
        });
        events.push(RuntimeEvent::RequestLifecycle {
            request_id: RequestId(1),
            lifecycle: orbit_models::RequestLifecycle::Completed,
        });
        let batch = events.drain(8).unwrap();
        assert!(batch.snapshot_required);
        assert_eq!(batch.events.len(), 2);
        assert!(batch.events.iter().all(|event| is_critical(event)));
    }

    #[test]
    fn stream_deltas_are_coalesced_without_history_cloning() {
        let events = EventBuffer::new(2);
        events.push(RuntimeEvent::StreamDelta {
            request_id: RequestId(1),
            bytes: 3,
        });
        events.push(RuntimeEvent::StreamDelta {
            request_id: RequestId(1),
            bytes: 4,
        });
        let batch = events.drain(8).unwrap();
        assert_eq!(batch.events.len(), 1);
        assert!(matches!(
            batch.events[0],
            RuntimeEvent::StreamDelta { bytes: 7, .. }
        ));
    }

    #[test]
    fn missing_provider_fails_closed_through_the_worker() {
        let mut worker = AgentRuntimeWorker::start_default(RuntimeWorkerConfig::default()).unwrap();
        let client = worker.client();
        let session_id = client.create_session(AgentMode::Agent).unwrap();
        client
            .submit_prompt(Some(session_id), "no provider".to_owned(), 1)
            .unwrap();
        let result = client.execute(RuntimeCommand::StartEligibleTask {
            context_window: 8_192,
            reserved_output: 1_024,
            safety_margin: 256,
            now_ms: 2,
        });
        assert!(matches!(
            result,
            Err(RuntimeWorkerError::Command(RuntimeError::NoEligibleModel(
                _
            )))
        ));
        assert_eq!(
            client
                .inspect()
                .unwrap()
                .task_queue
                .counts
                .get(&orbit_tasks::TaskState::Failed),
            Some(&1)
        );
        worker.shutdown().unwrap();
    }

    #[test]
    fn cli_adapter_reuses_the_worker_command_and_event_contract() {
        let mut worker = AgentRuntimeWorker::start_default(RuntimeWorkerConfig::default()).unwrap();
        let cli = worker.cli_client();
        let gpui = worker.gpui_client();
        let session_id = cli.create_session(AgentMode::Ask).unwrap();
        cli.submit_prompt(Some(session_id), "cli prompt".to_owned(), 1)
            .unwrap();
        gpui.execute(RuntimeCommand::SetMode {
            session_id,
            mode: AgentMode::Plan,
        })
        .unwrap();
        let batch = cli.events(Duration::from_secs(1)).unwrap();
        assert!(batch.events.iter().any(|event| {
            matches!(event, RuntimeEvent::SessionUpdated { session_id: id, .. } if *id == session_id)
        }));
        let snapshot = cli.inspect().unwrap();
        assert_eq!(snapshot.selected_session, Some(session_id));
        assert_eq!(snapshot.sessions[0].mode, AgentMode::Plan);
        worker.shutdown().unwrap();
    }

    #[test]
    fn cancellation_and_shutdown_keep_an_active_request_gated() {
        let mut worker = AgentRuntimeWorker::start_default(RuntimeWorkerConfig::default()).unwrap();
        let client = worker.client();
        client
            .execute(RuntimeCommand::RegisterModel {
                record: verified_model(),
            })
            .unwrap();
        client
            .execute(RuntimeCommand::RegisterProvider {
                provider: Box::new(TestProvider),
            })
            .unwrap();
        let session_id = client.create_session(AgentMode::Agent).unwrap();
        client
            .submit_prompt(Some(session_id), "stream".to_owned(), 1)
            .unwrap();
        let request = match client
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 2,
            })
            .unwrap()
        {
            RuntimeCommandResult::TaskStarted { request, .. } => request,
            _ => panic!("unexpected result"),
        };
        client
            .execute(RuntimeCommand::AcceptStreamEvent {
                event: StreamEvent {
                    event_id: orbit_models::EventId(1),
                    request_id: request.request_id,
                    attempt_id: request.attempt_id,
                    network_attempt: request.network_attempt,
                    kind: StreamEventKind::Chunk(vec![1, 2]),
                    observed_at_ms: 3,
                },
            })
            .unwrap();
        let cancelled = client.cancel(3).unwrap();
        assert!(matches!(
            cancelled,
            RuntimeCommandResult::CancellationRequested { .. }
        ));
        let snapshot = worker.shutdown().unwrap();
        assert!(snapshot.task_queue.active_task.is_some());
        let events = client.drain_events(64).unwrap();
        assert!(events.events.iter().any(|event| {
            matches!(event, RuntimeEvent::Error { message } if message.contains("unresolved"))
        }));
    }
}
