use crate::domain::{DomainCoordinator, DomainError, NetworkAttemptId};
use orbit_models::{
    EventId, EvidenceFreshness, MetricSource, ModelKey, PerformanceSample, ProviderId, RequestId,
    RequestLifecycle, RequestTiming, TokenSource, TokenUsage, UsageCompleteness, UsageEvent,
    UsageUpdate,
};
use orbit_tasks::{
    CancellationToken, FailureReason, ReconciliationOutcome, ReconciliationToken, TaskId,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderSignal {
    Event(StreamEvent),
    Failure {
        request_id: RequestId,
        attempt_id: orbit_models::AttemptId,
        network_attempt: NetworkAttemptId,
        error: ProviderError,
    },
}

pub trait ProviderAdapter: Send {
    fn authorization_fingerprint(&self) -> Option<[u8; 32]> {
        None
    }

    fn permits_turn(
        &self,
        _model: &ModelKey,
        _next: u64,
        _explicit: bool,
        _prompt: Option<&[u8]>,
    ) -> bool {
        true
    }
    fn provider(&self) -> ProviderId;
    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError>;
    fn start_explicit(
        &mut self,
        request: &ProviderRequest,
        _turn: ExplicitTurn,
    ) -> Result<(), ProviderError> {
        self.start(request)
    }
    fn cancel(&mut self, attempt: orbit_models::AttemptId) -> Result<(), ProviderError>;
    fn drain_events(&mut self) -> Vec<StreamEvent> {
        Vec::new()
    }

    fn set_event_sink(&mut self, _sink: Option<Arc<dyn Fn(ProviderSignal) + Send + Sync>>) {}
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderRequest {
    pub request_id: RequestId,
    pub attempt_id: orbit_models::AttemptId,
    pub network_attempt: NetworkAttemptId,
    pub model: ModelKey,
    pub payload: Vec<u8>,
    pub zero_cost_lock: bool,
}

pub struct ExplicitTurn {
    request_id: RequestId,
    model: ModelKey,
    prompt: [u8; 32],
    authorization: Option<[u8; 32]>,
}

impl ExplicitTurn {
    pub(crate) fn matches(
        &self,
        request: &ProviderRequest,
        authorization: Option<[u8; 32]>,
    ) -> bool {
        request.zero_cost_lock
            && request.request_id == self.request_id
            && request.model == self.model
            && authorization == self.authorization
            && self.prompt == <[u8; 32]>::from(Sha256::digest(&request.payload))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DispatchContext {
    pub session_id: u64,
    pub turn_id: u64,
    pub task_id: u64,
}

pub trait DispatchAuthorizer: Send {
    fn set_context(&mut self, context: DispatchContext);
    fn authorize(
        &mut self,
        receipt: &DispatchReceipt,
        request: &ProviderRequest,
        context: DispatchContext,
        now_ms: u64,
    ) -> Result<(), String>;
    fn mark_dispatch_boundary(
        &mut self,
        receipt: &DispatchReceipt,
        now_ms: u64,
    ) -> Result<(), String>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderError {
    Rejected,
    Transport,
    UnknownOutcome,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchReceipt {
    pub request_id: RequestId,
    pub attempt_id: orbit_models::AttemptId,
    pub network_attempt: NetworkAttemptId,
    pub model: ModelKey,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamEvent {
    pub event_id: EventId,
    pub request_id: RequestId,
    pub attempt_id: orbit_models::AttemptId,
    pub network_attempt: NetworkAttemptId,
    pub kind: StreamEventKind,
    pub observed_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StreamEventKind {
    Chunk(Vec<u8>),
    Usage {
        usage: TokenUsage,
        source: TokenSource,
        completeness: UsageCompleteness,
    },
    Completed {
        usage: TokenUsage,
        source: TokenSource,
        timing: Option<RequestTiming>,
    },
    Failed {
        usage: TokenUsage,
        source: TokenSource,
    },
    Cancelled,
    OutcomeUnknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventAcceptance {
    Applied(RequestLifecycle),
    Duplicate,
}

impl EventAcceptance {
    pub const fn lifecycle(self) -> Option<RequestLifecycle> {
        match self {
            Self::Applied(lifecycle) => Some(lifecycle),
            Self::Duplicate => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuotaReservationState {
    Reserved,
    Released,
    OutcomeUnknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaReservation {
    pub request_id: RequestId,
    pub attempt_id: orbit_models::AttemptId,
    pub model: ModelKey,
    pub state: QuotaReservationState,
}

#[derive(Debug, Eq, PartialEq)]
pub enum GatewayError {
    Domain(DomainError),
    ProviderNotRegistered(ProviderId),
    DuplicateProvider(ProviderId),
    DispatchRejected(orbit_models::RoutingDecision),
    UnknownRequest(RequestId),
    UnknownAttempt(orbit_models::AttemptId),
    StaleEvent,
    DuplicateEvent,
    InvalidState,
    Provider(ProviderError),
    OutcomeUnknown(orbit_models::AttemptId),
    CapacityExceeded(&'static str),
    DuplicateDispatch,
    DispatchAuthorization(String),
}

impl From<DomainError> for GatewayError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

struct RequestState {
    receipt: DispatchReceipt,
    lifecycle: RequestLifecycle,
    cancellation: Option<CancellationToken>,
    reconciliation: Option<ReconciliationToken>,
}

pub struct AiGateway {
    coordinator: DomainCoordinator,
    providers: BTreeMap<ProviderId, Box<dyn ProviderAdapter>>,
    requests: BTreeMap<RequestId, RequestState>,
    reservations: BTreeMap<orbit_models::AttemptId, QuotaReservation>,
    seen_events: BTreeSet<EventId>,
    next_request_id: u64,
    next_attempt_id: u64,
    request_capacity: usize,
    reservation_capacity: usize,
    event_capacity: usize,
    provider_event_sink: Option<Arc<dyn Fn(ProviderSignal) + Send + Sync>>,
    dispatch_authorizer: Option<Box<dyn DispatchAuthorizer>>,
    dispatch_context: DispatchContext,
}

impl AiGateway {
    pub(crate) fn bind_turn(&self, model: &ModelKey, prompt: &[u8]) -> Option<ExplicitTurn> {
        self.dispatch_authorizer.as_ref()?;
        let next = self.next_request_id.checked_add(1)?;
        let provider = self.providers.get(&model.provider)?;
        provider
            .permits_turn(model, next, true, Some(prompt))
            .then(|| ExplicitTurn {
                request_id: RequestId(next),
                model: model.clone(),
                prompt: Sha256::digest(prompt).into(),
                authorization: provider.authorization_fingerprint(),
            })
    }

    pub(crate) fn permits_turn(
        &self,
        model: &ModelKey,
        explicit: bool,
        prompt: Option<&[u8]>,
    ) -> bool {
        self.providers.get(&model.provider).is_none_or(|adapter| {
            self.next_request_id
                .checked_add(1)
                .is_some_and(|next| adapter.permits_turn(model, next, explicit, prompt))
        })
    }

    pub(crate) fn observe_persisted_request(&mut self, request: u64, attempt: u64, network: u64) {
        self.next_request_id = self.next_request_id.max(request);
        self.next_attempt_id = self.next_attempt_id.max(attempt);
        self.coordinator.observe_network_attempt(network);
    }

    pub fn new(coordinator: DomainCoordinator) -> Self {
        Self::new_with_capacities(coordinator, 128, 128, 512)
    }

    pub fn new_with_capacities(
        coordinator: DomainCoordinator,
        request_capacity: usize,
        reservation_capacity: usize,
        event_capacity: usize,
    ) -> Self {
        Self {
            coordinator,
            providers: BTreeMap::new(),
            requests: BTreeMap::new(),
            reservations: BTreeMap::new(),
            seen_events: BTreeSet::new(),
            next_request_id: 0,
            next_attempt_id: 0,
            request_capacity,
            reservation_capacity,
            event_capacity,
            provider_event_sink: None,
            dispatch_authorizer: None,
            dispatch_context: DispatchContext::default(),
        }
    }

    pub fn set_dispatch_authorizer(&mut self, authorizer: Box<dyn DispatchAuthorizer>) {
        self.dispatch_authorizer = Some(authorizer);
    }

    pub fn set_dispatch_context(&mut self, context: DispatchContext) {
        self.dispatch_context = context;
        if let Some(authorizer) = self.dispatch_authorizer.as_mut() {
            authorizer.set_context(context);
        }
    }

    pub fn coordinator(&self) -> &DomainCoordinator {
        &self.coordinator
    }

    pub fn coordinator_mut(&mut self) -> &mut DomainCoordinator {
        &mut self.coordinator
    }

    pub fn register_provider(
        &mut self,
        mut provider: Box<dyn ProviderAdapter>,
    ) -> Result<(), GatewayError> {
        let id = provider.provider();
        if !orbit_models::approved_provider_targets().contains(&id) {
            return Err(GatewayError::ProviderNotRegistered(id));
        }
        if self.providers.contains_key(&id) {
            return Err(GatewayError::DuplicateProvider(id));
        }
        provider.set_event_sink(self.provider_event_sink.clone());
        self.providers.insert(id, provider);
        Ok(())
    }

    pub fn set_provider_event_sink(
        &mut self,
        sink: Option<Arc<dyn Fn(ProviderSignal) + Send + Sync>>,
    ) {
        self.provider_event_sink = sink.clone();
        for provider in self.providers.values_mut() {
            provider.set_event_sink(sink.clone());
        }
    }

    pub fn dispatch(
        &mut self,
        task_id: TaskId,
        model: ModelKey,
        payload: Vec<u8>,
        routing_request: orbit_models::RoutingRequest,
        now_ms: u64,
    ) -> Result<DispatchReceipt, GatewayError> {
        self.dispatch_turn(task_id, model, payload, routing_request, now_ms, None)
    }

    pub(crate) fn dispatch_turn(
        &mut self,
        task_id: TaskId,
        model: ModelKey,
        payload: Vec<u8>,
        mut routing_request: orbit_models::RoutingRequest,
        now_ms: u64,
        turn: Option<ExplicitTurn>,
    ) -> Result<DispatchReceipt, GatewayError> {
        let binding = self
            .coordinator
            .active_binding()
            .ok_or(DomainError::NoActiveExecution)?;
        if binding.task_id != task_id {
            return Err(GatewayError::InvalidState);
        }
        let adapter = self
            .providers
            .get(&model.provider)
            .ok_or(GatewayError::ProviderNotRegistered(model.provider))?;
        routing_request.mode = orbit_models::RoutingMode::ExplicitPreferred;
        routing_request.preferred_model = Some(model.clone());
        routing_request.now_ms = now_ms;
        let decision = self.coordinator.route(&routing_request);
        if decision.selected.as_ref() != Some(&model) {
            return Err(GatewayError::DispatchRejected(decision));
        }
        if self
            .requests
            .values()
            .any(|state| state.receipt.network_attempt == binding.network_attempt)
        {
            return Err(GatewayError::DuplicateDispatch);
        }
        if self.requests.len() >= self.request_capacity {
            return Err(GatewayError::CapacityExceeded("requests"));
        }
        if self.reservations.len() >= self.reservation_capacity {
            return Err(GatewayError::CapacityExceeded("reservations"));
        }
        let request_id = Self::next_id(self.next_request_id)?;
        let attempt_id = Self::next_id(self.next_attempt_id)?;
        let receipt = DispatchReceipt {
            request_id: RequestId(request_id),
            attempt_id: orbit_models::AttemptId(attempt_id),
            network_attempt: binding.network_attempt,
            model: model.clone(),
        };
        let request = ProviderRequest {
            request_id: receipt.request_id,
            attempt_id: receipt.attempt_id,
            network_attempt: receipt.network_attempt,
            model: model.clone(),
            payload,
            zero_cost_lock: routing_request.zero_cost_lock,
        };
        if turn.as_ref().is_some_and(|turn| {
            self.dispatch_authorizer.is_none()
                || !turn.matches(&request, adapter.authorization_fingerprint())
        }) || !adapter.permits_turn(&model, request_id, turn.is_some(), Some(&request.payload))
        {
            return Err(GatewayError::Provider(ProviderError::Rejected));
        }
        self.coordinator.select_model(&routing_request)?;
        self.next_request_id = request_id;
        self.next_attempt_id = attempt_id;
        if let Some(authorizer) = self.dispatch_authorizer.as_mut() {
            authorizer
                .authorize(&receipt, &request, self.dispatch_context, now_ms)
                .map_err(GatewayError::DispatchAuthorization)?;
            authorizer
                .mark_dispatch_boundary(&receipt, now_ms)
                .map_err(GatewayError::DispatchAuthorization)?;
        }
        let state = RequestState {
            receipt: receipt.clone(),
            lifecycle: RequestLifecycle::Started,
            cancellation: None,
            reconciliation: None,
        };
        self.requests.insert(receipt.request_id, state);
        self.reservations.insert(
            receipt.attempt_id,
            QuotaReservation {
                request_id: receipt.request_id,
                attempt_id: receipt.attempt_id,
                model: model.clone(),
                state: QuotaReservationState::Reserved,
            },
        );
        let provider = self
            .providers
            .get_mut(&model.provider)
            .ok_or(GatewayError::ProviderNotRegistered(model.provider))?;
        let provider_result = match turn {
            Some(turn) => provider.start_explicit(&request, turn),
            None => provider.start(&request),
        };
        match provider_result {
            Ok(()) => Ok(receipt),
            Err(ProviderError::Rejected) => {
                self.requests.remove(&receipt.request_id);
                self.reservations.remove(&receipt.attempt_id);
                Err(GatewayError::Provider(ProviderError::Rejected))
            }
            Err(ProviderError::Transport) => {
                let mut state = self.requests.remove(&receipt.request_id).unwrap();
                state.reconciliation = Some(self.coordinator.mark_outcome_unknown(now_ms)?);
                self.requests.insert(receipt.request_id, state);
                self.reservations
                    .get_mut(&receipt.attempt_id)
                    .unwrap()
                    .state = QuotaReservationState::OutcomeUnknown;
                Err(GatewayError::OutcomeUnknown(receipt.attempt_id))
            }
            Err(ProviderError::UnknownOutcome) => {
                self.requests
                    .get_mut(&receipt.request_id)
                    .unwrap()
                    .reconciliation = Some(self.coordinator.mark_outcome_unknown(now_ms)?);
                self.reservations
                    .get_mut(&receipt.attempt_id)
                    .unwrap()
                    .state = QuotaReservationState::OutcomeUnknown;
                Err(GatewayError::OutcomeUnknown(receipt.attempt_id))
            }
        }
    }

    pub fn drain_provider_events(&mut self) -> Vec<StreamEvent> {
        self.providers
            .values_mut()
            .flat_map(|provider| provider.drain_events())
            .collect()
    }

    pub fn accept_event(&mut self, event: StreamEvent) -> Result<EventAcceptance, GatewayError> {
        let request = self
            .requests
            .get(&event.request_id)
            .ok_or(GatewayError::UnknownRequest(event.request_id))?;
        if request.receipt.attempt_id != event.attempt_id
            || request.receipt.network_attempt != event.network_attempt
        {
            return Err(GatewayError::StaleEvent);
        }
        if self.seen_events.contains(&event.event_id) {
            return Ok(EventAcceptance::Duplicate);
        }
        if self.seen_events.len() >= self.event_capacity {
            return Err(GatewayError::CapacityExceeded("events"));
        }
        if request.lifecycle.is_terminal() {
            return Err(GatewayError::StaleEvent);
        }
        if request.reconciliation.is_some() {
            return Err(GatewayError::StaleEvent);
        }
        let request_id = event.request_id;
        let attempt_id = event.attempt_id;
        let model = request.receipt.model.clone();
        let observed_at_ms = event.observed_at_ms;
        let acceptance = match event.kind {
            StreamEventKind::Chunk(_) => {
                self.requests.get_mut(&request_id).unwrap().lifecycle = RequestLifecycle::Streaming;
                EventAcceptance::Applied(RequestLifecycle::Streaming)
            }
            StreamEventKind::Usage {
                usage,
                source,
                completeness,
            } => {
                self.record_usage(UsageEvent {
                    event_id: event.event_id,
                    request_id,
                    attempt_id,
                    model,
                    lifecycle: RequestLifecycle::Streaming,
                    usage,
                    source,
                    completeness,
                    observed_at_ms,
                })?;
                self.requests.get_mut(&request_id).unwrap().lifecycle = RequestLifecycle::Streaming;
                EventAcceptance::Applied(RequestLifecycle::Streaming)
            }
            StreamEventKind::Completed {
                usage,
                source,
                timing,
            } => {
                self.record_usage(UsageEvent {
                    event_id: event.event_id,
                    request_id,
                    attempt_id,
                    model: model.clone(),
                    lifecycle: RequestLifecycle::Completed,
                    usage: usage.clone(),
                    source,
                    completeness: UsageCompleteness::Final,
                    observed_at_ms,
                })?;
                if let Some(sample) = performance_sample(timing, &usage, observed_at_ms) {
                    self.coordinator.record_performance(model, sample);
                }
                self.coordinator.complete(observed_at_ms)?;
                self.requests.get_mut(&request_id).unwrap().lifecycle = RequestLifecycle::Completed;
                self.release(attempt_id);
                EventAcceptance::Applied(RequestLifecycle::Completed)
            }
            StreamEventKind::Failed { usage, source } => {
                self.record_usage(UsageEvent {
                    event_id: event.event_id,
                    request_id,
                    attempt_id,
                    model,
                    lifecycle: RequestLifecycle::Failed,
                    usage,
                    source,
                    completeness: UsageCompleteness::Final,
                    observed_at_ms,
                })?;
                self.coordinator
                    .fail(FailureReason::ExecutionFailed, observed_at_ms)?;
                self.requests.get_mut(&request_id).unwrap().lifecycle = RequestLifecycle::Failed;
                self.release(attempt_id);
                EventAcceptance::Applied(RequestLifecycle::Failed)
            }
            StreamEventKind::Cancelled => {
                let token = self
                    .requests
                    .get_mut(&request_id)
                    .and_then(|state| state.cancellation.take())
                    .ok_or(GatewayError::InvalidState)?;
                self.coordinator
                    .confirm_cancellation(token, observed_at_ms)?;
                self.requests.get_mut(&request_id).unwrap().lifecycle = RequestLifecycle::Cancelled;
                self.release(attempt_id);
                EventAcceptance::Applied(RequestLifecycle::Cancelled)
            }
            StreamEventKind::OutcomeUnknown => {
                let token = self.coordinator.mark_outcome_unknown(observed_at_ms)?;
                self.requests.get_mut(&request_id).unwrap().reconciliation = Some(token);
                if let Some(reservation) = self.reservations.get_mut(&attempt_id) {
                    reservation.state = QuotaReservationState::OutcomeUnknown;
                }
                EventAcceptance::Applied(RequestLifecycle::Streaming)
            }
        };
        self.seen_events.insert(event.event_id);
        Ok(acceptance)
    }

    pub fn request_cancellation(
        &mut self,
        request_id: RequestId,
        now_ms: u64,
    ) -> Result<(), GatewayError> {
        let receipt = self
            .requests
            .get(&request_id)
            .ok_or(GatewayError::UnknownRequest(request_id))?
            .receipt
            .clone();
        let token = self.coordinator.request_cancellation(now_ms)?;
        self.requests.get_mut(&request_id).unwrap().cancellation = Some(token);
        let provider_result = self
            .providers
            .get_mut(&receipt.model.provider)
            .ok_or(GatewayError::ProviderNotRegistered(receipt.model.provider))?
            .cancel(receipt.attempt_id);
        match provider_result {
            Ok(()) => Ok(()),
            Err(ProviderError::UnknownOutcome) => {
                let reconciliation = self.coordinator.mark_outcome_unknown(now_ms)?;
                self.requests.get_mut(&request_id).unwrap().reconciliation = Some(reconciliation);
                if let Some(reservation) = self.reservations.get_mut(&receipt.attempt_id) {
                    reservation.state = QuotaReservationState::OutcomeUnknown;
                }
                Err(GatewayError::OutcomeUnknown(receipt.attempt_id))
            }
            Err(error) => Err(GatewayError::Provider(error)),
        }
    }

    pub fn reconcile_outcome(
        &mut self,
        attempt_id: orbit_models::AttemptId,
        consumed: bool,
        now_ms: u64,
    ) -> Result<(), GatewayError> {
        let (request_id, state) = self
            .reservations
            .get(&attempt_id)
            .map(|reservation| (reservation.request_id, reservation.state))
            .ok_or(GatewayError::UnknownAttempt(attempt_id))?;
        if state != QuotaReservationState::OutcomeUnknown {
            return Err(GatewayError::InvalidState);
        }
        let token = self
            .requests
            .get_mut(&request_id)
            .and_then(|state| state.reconciliation.take())
            .ok_or(GatewayError::InvalidState)?;
        let outcome = if consumed {
            ReconciliationOutcome::Completed
        } else {
            ReconciliationOutcome::Failed
        };
        self.coordinator.reconcile(token, outcome, now_ms)?;
        self.reservations.get_mut(&attempt_id).unwrap().state = QuotaReservationState::Released;
        self.requests.get_mut(&request_id).unwrap().lifecycle = if consumed {
            RequestLifecycle::Completed
        } else {
            RequestLifecycle::Failed
        };
        Ok(())
    }

    pub fn reservation(&self, attempt_id: orbit_models::AttemptId) -> Option<&QuotaReservation> {
        self.reservations.get(&attempt_id)
    }

    fn record_usage(&mut self, event: UsageEvent) -> Result<UsageUpdate, GatewayError> {
        self.coordinator
            .record_usage(event)
            .map_err(GatewayError::from)
    }

    fn release(&mut self, attempt_id: orbit_models::AttemptId) {
        if let Some(reservation) = self.reservations.get_mut(&attempt_id) {
            reservation.state = QuotaReservationState::Released;
        }
    }

    fn next_id(counter: u64) -> Result<u64, GatewayError> {
        counter.checked_add(1).ok_or(GatewayError::InvalidState)
    }
}

#[cfg(test)]
#[test]
fn explicit_turn_binds_exact_payload_model_identity_and_authorization() {
    let mut request = ProviderRequest {
        request_id: RequestId(7),
        attempt_id: orbit_models::AttemptId(1),
        network_attempt: NetworkAttemptId::new(1),
        model: ModelKey::new(ProviderId::Groq, "synthetic").unwrap(),
        payload: "xin 🌍\n".as_bytes().to_vec(),
        zero_cost_lock: true,
    };
    let authorization = Some([1; 32]);
    let turn = ExplicitTurn {
        request_id: request.request_id,
        model: request.model.clone(),
        prompt: Sha256::digest(&request.payload).into(),
        authorization,
    };
    assert!(turn.matches(&request, authorization));
    assert!(!turn.matches(&request, None));
    assert!(!turn.matches(&request, Some([2; 32])));
    assert_eq!(request.payload.pop(), Some(b'\n'));
    assert!(!turn.matches(&request, authorization));
    request.payload.push(b'\n');
    request.zero_cost_lock = false;
    assert!(!turn.matches(&request, authorization));
    request.zero_cost_lock = true;
    request.request_id = RequestId(8);
    assert!(!turn.matches(&request, authorization));
    request.request_id = RequestId(7);
    request.model = ModelKey::new(ProviderId::Groq, "other").unwrap();
    assert!(!turn.matches(&request, authorization));
}

fn performance_sample(
    timing: Option<RequestTiming>,
    usage: &TokenUsage,
    observed_at_ms: u64,
) -> Option<PerformanceSample> {
    let timing = timing?;
    let ttft_ms = timing
        .ttft()
        .ok()
        .flatten()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok());
    let output_tps_milli = usage
        .output_tokens
        .and_then(|tokens| timing.output_tps_milli(tokens).ok().flatten());
    if ttft_ms.is_none() && output_tps_milli.is_none() {
        return None;
    }
    Some(PerformanceSample {
        ttft_ms,
        output_tps_milli,
        source: MetricSource::Observed,
        observed_at_ms,
        freshness: EvidenceFreshness::Fresh,
    })
}
