use crate::gateway::{
    ExplicitTurn, ProviderAdapter, ProviderError, ProviderRequest, StreamEvent, StreamEventKind,
};
use futures::{
    StreamExt,
    executor::block_on,
    future::{AbortHandle, Abortable},
};
use http_client::{
    AsyncBody, HttpClient, RedirectPolicy, Request, RequestTimeout, Response, Url,
    http::{HeaderValue, Method},
};
use open_ai::{ChatCompletionStreamEvent, MessageContent, RequestMessage, StreamOptions};
use orbit_models::{AttemptId, EventId, ProviderId, TokenSource, TokenUsage, UsageCompleteness};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fmt,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

const MAX_PROMPT_BYTES: usize = 1_048_576;
const MAX_EVENT_BYTES: usize = 1_048_576;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

pub(crate) type ProviderRegistration = (Box<dyn ProviderAdapter>, Vec<orbit_models::ModelRecord>);

pub(crate) fn validate_registration(
    provider: ProviderId,
    models: &[orbit_models::ModelRecord],
) -> Result<(), crate::RuntimeWorkerError> {
    use orbit_models::{AccessState, Availability, EvidenceFreshness, ProviderTerms};

    let mut keys = std::collections::BTreeSet::new();
    if models.is_empty()
        || models.iter().any(|model| {
            model.key.provider != provider
                || !keys.insert(&model.key)
                || model.access != AccessState::Authorized
                || model.provider_terms != ProviderTerms::Allowed
                || model.availability != Availability::Available
                || !model.cost.zero_cost_eligible()
                || model.cost_freshness != EvidenceFreshness::Fresh
                || model.metadata_freshness != EvidenceFreshness::Fresh
                || model.metadata_provenance.trim().is_empty()
        })
    {
        return Err(crate::RuntimeWorkerError::Protocol(
            "Provider model configuration rejected by policy".into(),
        ));
    }
    Ok(())
}

#[cfg(any(debug_assertions, test))]
pub(crate) fn configured_provider(
    provider: ProviderId,
    client: Arc<dyn HttpClient>,
    credential: String,
    models: Vec<orbit_models::ModelRecord>,
) -> Result<ProviderRegistration, ProviderConfigError> {
    if !credential.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(ProviderConfigError::InvalidCredential);
    }
    let mut adapter = match provider {
        ProviderId::Groq => GroqProvider::new(client, credential)?.0,
        ProviderId::OpenRouter => OpenRouterProvider::new(client, credential)?.0,
        _ => return Err(ProviderConfigError::InvalidEndpoint),
    };
    adapter.fixture = true;
    Ok((Box::new(adapter), models))
}

#[cfg(debug_assertions)]
pub(crate) fn disposable_providers(
    path: &std::path::Path,
) -> Result<Vec<ProviderRegistration>, crate::RuntimeWorkerError> {
    use orbit_models::{
        AccessState, Availability, Capability, CostClassification, EvidenceFreshness, ModelKey,
        ModelRecord, ProviderTerms,
    };
    let denied =
        || crate::RuntimeWorkerError::Protocol("Expected an isolated native review fixture".into());
    let profile = std::env::var_os("ORBIT_PROFILE")
        .map(std::path::PathBuf::from)
        .ok_or_else(denied)?;
    if std::env::var("ORBIT_PROFILE_MODE").as_deref() != Ok("disposable")
        || std::env::var("ORBIT_REQUIRE_DISPOSABLE_PROFILE").as_deref() != Ok("1")
        || !profile.is_absolute()
        || path.ancestors().nth(3).and_then(|p| p.canonicalize().ok())
            != Some(profile.canonicalize().map_err(|_| denied())?)
        || std::fs::read_to_string(profile.join(".orbit-disposable-profile"))
            .as_deref()
            .ok()
            != Some("native-review-fixture")
    {
        return Err(denied());
    }
    struct Offline;
    impl HttpClient for Offline {
        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }
        fn proxy(&self) -> Option<&Url> {
            None
        }
        fn send(
            &self,
            _: Request<AsyncBody>,
        ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
            Box::pin(async {
                let started = std::time::Instant::now();
                let stream = futures::stream::iter(
                    ["Offline ", "fixture ", "response."]
                        .map(|text| {
                            format!(
                                "data: {}\n\n",
                                serde_json::json!({"choices":[{"delta":{"content":text}}]})
                            )
                        })
                        .into_iter()
                        .chain(["data: [DONE]\n\n".to_owned()]),
                )
                .enumerate()
                .then(move |(index, line)| async move {
                    smol::Timer::at(started + Duration::from_millis(450 * (index as u64 + 1)))
                        .await;
                    Ok::<_, std::io::Error>(line.into_bytes())
                });
                Ok(Response::builder()
                    .status(200)
                    .body(AsyncBody::from_reader(
                        futures::TryStreamExt::into_async_read(Box::pin(stream)),
                    ))?)
            })
        }
    }
    [ProviderId::Groq, ProviderId::OpenRouter]
        .into_iter()
        .map(|provider| {
            let model = ModelRecord {
                key: ModelKey::new(provider, "offline-fixture").map_err(|_| denied())?,
                display_name: format!("{provider:?} offline fixture"),
                capabilities: std::collections::BTreeSet::from([Capability::Chat]),
                context_limit: Some(8192),
                output_limit: Some(1024),
                access: AccessState::Authorized,
                provider_terms: ProviderTerms::Allowed,
                availability: Availability::Available,
                cost: CostClassification::VerifiedFree,
                cost_freshness: EvidenceFreshness::Fresh,
                benchmark: None,
                metadata_freshness: EvidenceFreshness::Fresh,
                metadata_provenance: "offline-fixture".into(),
            };
            configured_provider(
                provider,
                Arc::new(Offline),
                "offline-only".into(),
                vec![model],
            )
            .map_err(|_| denied())
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderConfigError {
    EmptyCredential,
    InvalidCredential,
    InvalidEndpoint,
}

impl fmt::Display for ProviderConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCredential => formatter.write_str("provider credential is empty"),
            Self::InvalidCredential => formatter.write_str("invalid provider credential"),
            Self::InvalidEndpoint => {
                formatter.write_str("provider endpoint is not an approved HTTPS destination")
            }
        }
    }
}

impl std::error::Error for ProviderConfigError {}

struct PolicyHttpClient {
    inner: Arc<dyn HttpClient>,
    endpoint: Url,
}

impl PolicyHttpClient {
    fn new(inner: Arc<dyn HttpClient>, endpoint: &str) -> Result<Self, ProviderConfigError> {
        let endpoint = endpoint
            .parse::<Url>()
            .map_err(|_| ProviderConfigError::InvalidEndpoint)?;
        if endpoint.scheme() != "https" || endpoint.host_str().is_none() {
            return Err(ProviderConfigError::InvalidEndpoint);
        }
        Ok(Self { inner, endpoint })
    }
}

impl HttpClient for PolicyHttpClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        self.inner.user_agent()
    }

    fn proxy(&self) -> Option<&Url> {
        self.inner.proxy()
    }

    fn send(
        &self,
        mut request: Request<AsyncBody>,
    ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let valid_destination = request.method() == Method::POST
            && request.uri().to_string() == format!("{}/chat/completions", self.endpoint);
        if !valid_destination {
            return Box::pin(async {
                Err(anyhow::anyhow!("provider destination rejected by policy"))
            });
        }
        request.extensions_mut().insert(RedirectPolicy::NoFollow);
        request
            .extensions_mut()
            .insert(RequestTimeout(REQUEST_TIMEOUT));
        self.inner.send(request)
    }
}

#[cfg(windows)]
enum GrantBinding {
    Legacy { prompt: String },
    StoredKey,
}

#[cfg(windows)]
struct LiveGrant {
    input_limit: u64,
    fingerprint: [u8; 32],
    request_id: u64,
    binding: GrantBinding,
    output: u64,
    expires: u64,
    verified: u64,
    model: orbit_models::ModelKey,
}

#[cfg(windows)]
type VerifiedRegistration = (LiveGrant, String, orbit_models::ModelRecord);

#[cfg(windows)]
struct LiveAccess {
    grant: LiveGrant,
    reload: Box<dyn Fn() -> Option<VerifiedRegistration> + Send + Sync>,
}

#[cfg(windows)]
impl LiveAccess {
    fn credential(&self) -> Option<String> {
        let (current, key, _) = (self.reload)()?;
        (self.grant.fingerprint == current.fingerprint
            && self.grant.request_id == current.request_id)
            .then_some(key)
    }
}

#[cfg(windows)]
fn clock_ms() -> Option<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis()
        .try_into()
        .ok()
}

#[cfg(windows)]
impl LiveGrant {
    fn parse(
        provider: ProviderId,
        target: String,
        raw: &str,
        next: u64,
        now: u64,
        read_key: impl FnOnce() -> Option<String>,
    ) -> Option<VerifiedRegistration> {
        use orbit_models::{
            AccessState, Availability, Capability, CostClassification, EvidenceFreshness, ModelKey,
            ModelRecord, ProviderTerms,
        };
        use sha2::{Digest, Sha256};
        let data: Value = serde_json::from_str(raw).ok()?;
        let name = data["model"].as_str()?;
        let verified = data["verified_at_ms"].as_u64()?;
        let expires = data["expires_at_ms"].as_u64()?;
        let output = data["output_limit"].as_u64()?;
        let context = data["context_limit"].as_u64()?;
        if !matches!(provider, ProviderId::Groq | ProviderId::OpenRouter)
            || data["provider"].as_str()? != provider.as_str()
            || data["credential_reference"].as_str()? != target
            || ![
                "access_authorized",
                "terms_allowed",
                "verified_free",
                "available",
                "chat",
                "dispatch_authorized",
            ]
            .iter()
            .all(|k| data[*k] == true)
            || data["remaining_requests"].as_u64()? == 0
            || data["remaining_tokens"].as_u64()? < context
            || next == 0
            || verified > now
            || expires <= now
            || expires.checked_sub(verified)? > 300_000
            || output == 0
            || context <= output.min(1024).checked_add(256)?
            || output > context
            || name.is_empty()
            || name.len() > 128
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/:".contains(&b))
            || name.trim_end_matches(":free").contains(':')
            || name.matches(':').count() > 1
            || (provider == ProviderId::Groq && name.contains(':'))
            || (provider == ProviderId::OpenRouter && !name.ends_with(":free"))
        {
            return None;
        }
        let (binding, api_key) = match data.get("kind") {
            None => {
                let prompt = data["prompt_sha256"].as_str()?;
                if data["request_id"].as_u64()? != next
                    || prompt.len() != 64
                    || !prompt.bytes().all(|b| b.is_ascii_hexdigit())
                    || data.get("credential_sha256").is_some()
                    || data.get("quota_after_request_id").is_some()
                {
                    return None;
                }
                (
                    GrantBinding::Legacy {
                        prompt: prompt.to_owned(),
                    },
                    data["api_key"].as_str()?.to_owned(),
                )
            }
            Some(kind) if kind == "orbit.provider-evidence.v1" => {
                if data.get("api_key").is_some()
                    || data.get("prompt_sha256").is_some()
                    || data.get("request_id").is_some()
                    || data["quota_after_request_id"].as_u64()?.checked_add(1)? != next
                {
                    return None;
                }
                let fingerprint = data["credential_sha256"].as_str()?;
                let key = read_key()?;
                if fingerprint != format!("{:x}", Sha256::digest(key.as_bytes())) {
                    return None;
                }
                (GrantBinding::StoredKey, key)
            }
            Some(_) => return None,
        };
        if api_key.is_empty()
            || name.contains(&api_key)
            || !api_key.bytes().all(|b| b.is_ascii_graphic())
        {
            return None;
        }
        let key = ModelKey::new(provider, name).ok()?;
        let record = ModelRecord {
            key: key.clone(),
            display_name: name.into(),
            capabilities: std::collections::BTreeSet::from([Capability::Chat]),
            context_limit: Some(context),
            output_limit: Some(output),
            access: AccessState::Authorized,
            provider_terms: ProviderTerms::Allowed,
            availability: Availability::Available,
            cost: CostClassification::VerifiedFree,
            cost_freshness: EvidenceFreshness::Fresh,
            benchmark: None,
            metadata_freshness: EvidenceFreshness::Fresh,
            metadata_provenance: target,
        };
        Some((
            Self {
                fingerprint: Sha256::digest(raw.as_bytes()).into(),
                input_limit: context - output.min(1024) - 256,
                request_id: next,
                binding,
                output: output.min(1024),
                expires,
                verified,
                model: key,
            },
            api_key,
            record,
        ))
    }

    fn permits_turn(
        &self,
        model: &orbit_models::ModelKey,
        next: u64,
        prompt: Option<&[u8]>,
        now: u64,
    ) -> bool {
        use sha2::{Digest, Sha256};
        (self.verified..self.expires).contains(&now)
            && self.request_id == next
            && model == &self.model
            && prompt.is_none_or(|bytes| {
                bytes.len() <= MAX_PROMPT_BYTES
                    && bytes.len() as u64 <= self.input_limit
                    && match &self.binding {
                        GrantBinding::Legacy { prompt } => {
                            *prompt == format!("{:x}", Sha256::digest(bytes))
                        }
                        GrantBinding::StoredKey => true,
                    }
            })
    }
}

pub(crate) fn credential_profile(path: &std::path::Path) -> Option<std::path::PathBuf> {
    fn unmarked(path: &std::path::Path) -> bool {
        path.ancestors().skip(1).all(|parent| {
            parent
                .join(".orbit-disposable-profile")
                .symlink_metadata()
                .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
        })
    }
    if !path.is_absolute()
        || std::env::var_os("ORBIT_OFFLINE_PROVIDER_FIXTURE").is_some()
        || std::env::var_os("ORBIT_REQUIRE_DISPOSABLE_PROFILE").is_some()
        || std::env::var_os("ORBIT_PROFILE_MODE").is_some()
        || !unmarked(path)
    {
        return None;
    }
    let canonical = path.canonicalize().ok()?;
    let temp = std::env::temp_dir().canonicalize().ok()?;
    (!canonical.starts_with(&temp) && unmarked(&canonical)).then_some(canonical)
}

#[cfg(windows)]
pub fn credential_reference(path: &std::path::Path, name: &str) -> Option<String> {
    use sha2::{Digest, Sha256};
    if !matches!(name, "groq" | "openrouter") {
        return None;
    }
    let canonical = credential_profile(path)?;
    let scope = format!(
        "profile-{:x}",
        Sha256::digest(canonical.to_str()?.as_bytes())
    );
    Some(orbit_core::credential_namespace(name, &scope))
}

#[cfg(windows)]
pub(crate) fn discover_verified(
    path: &std::path::Path,
    name: &str,
    next: u64,
) -> Option<ProviderRegistration> {
    let id = match name {
        "groq" => ProviderId::Groq,
        "openrouter" => ProviderId::OpenRouter,
        _ => return None,
    };
    let target = credential_reference(path, name)?;
    let path = path.to_owned();
    let reload = move || {
        let name = id.as_str();
        if std::env::var("ORBIT_LIVE_PROVIDER").ok()? != name
            || credential_reference(&path, name)? != target
        {
            return None;
        }
        let raw = crate::worker::read_orbit_grant(&target)?;
        LiveGrant::parse(id, target.clone(), &raw, next, clock_ms()?, || {
            crate::onboarding::read_key(&path, name)
        })
    };
    let registration = reload()?;
    let client = Arc::new(reqwest_client::ReqwestClient::user_agent("Orbit").ok()?);
    verified_adapter(client, registration, Box::new(reload))
}

#[cfg(windows)]
fn verified_adapter(
    client: Arc<dyn HttpClient>,
    (grant, key, record): VerifiedRegistration,
    reload: Box<dyn Fn() -> Option<VerifiedRegistration> + Send + Sync>,
) -> Option<ProviderRegistration> {
    let mut adapter = match grant.model.provider {
        ProviderId::Groq => GroqProvider::new(client, key).ok()?.0,
        ProviderId::OpenRouter => OpenRouterProvider::new(client, key).ok()?.0,
        _ => return None,
    };
    adapter.credential = ProviderCredential::Live(Arc::new(LiveAccess { grant, reload }));
    Some((Box::new(adapter), vec![record]))
}

#[derive(Clone)]
enum ProviderCredential {
    Direct(Arc<String>),
    #[cfg(windows)]
    Live(Arc<LiveAccess>),
}

#[derive(Clone)]
struct OpenAiCompatibleProvider {
    fixture: bool,
    id: ProviderId,
    name: &'static str,
    endpoint: &'static str,
    credential: ProviderCredential,
    client: Arc<PolicyHttpClient>,
    events: Arc<Mutex<Vec<StreamEvent>>>,
    active: Arc<Mutex<BTreeMap<AttemptId, AbortHandle>>>,
    next_event_id: Arc<AtomicU64>,
    sink: Option<Arc<dyn Fn(crate::gateway::ProviderSignal) + Send + Sync>>,
}

impl OpenAiCompatibleProvider {
    fn new(
        id: ProviderId,
        name: &'static str,
        endpoint: &'static str,
        client: Arc<dyn HttpClient>,
        credential: impl Into<String>,
    ) -> Result<Self, ProviderConfigError> {
        let credential = credential.into();
        if credential.trim().is_empty() {
            return Err(ProviderConfigError::EmptyCredential);
        }
        Ok(Self {
            id,
            name,
            endpoint,
            credential: ProviderCredential::Direct(Arc::new(credential)),
            fixture: false,
            client: Arc::new(PolicyHttpClient::new(client, endpoint)?),
            events: Arc::new(Mutex::new(Vec::new())),
            active: Arc::new(Mutex::new(BTreeMap::new())),
            next_event_id: Arc::new(AtomicU64::new(0)),
            sink: None,
        })
    }

    fn event(&self, request: &ProviderRequest, kind: StreamEventKind) -> Result<(), ProviderError> {
        let event_id = self.next_event_id.fetch_add(1, Ordering::Relaxed) + 1;
        let event = StreamEvent {
            event_id: EventId(event_id),
            request_id: request.request_id,
            attempt_id: request.attempt_id,
            network_attempt: request.network_attempt,
            kind,
            observed_at_ms: 0,
        };
        if let Some(sink) = &self.sink {
            sink(crate::gateway::ProviderSignal::Event(event));
        } else {
            self.events
                .lock()
                .map_err(|_| ProviderError::Transport)?
                .push(event);
        }
        Ok(())
    }

    async fn start_stream(
        &self,
        request: &ProviderRequest,
        handle: &AbortHandle,
        _turn: Option<ExplicitTurn>,
    ) -> Result<(), ProviderError> {
        if let Ok(mut events) = self.events.lock() {
            events.clear();
        }
        if request.model.provider != self.id
            || !request.zero_cost_lock
            || request.payload.len() > MAX_PROMPT_BYTES
        {
            return Err(ProviderError::Rejected);
        }
        let prompt = std::str::from_utf8(&request.payload).map_err(|_| ProviderError::Rejected)?;
        let (credential, max_tokens) = match &self.credential {
            ProviderCredential::Direct(key) if self.fixture => (key.clone(), None),
            ProviderCredential::Direct(_) => return Err(ProviderError::Rejected),
            #[cfg(windows)]
            ProviderCredential::Live(access) => {
                if !_turn.is_some_and(|turn| turn.matches(request, Some(access.grant.fingerprint)))
                {
                    return Err(ProviderError::Rejected);
                }
                let key = access.credential().ok_or(ProviderError::Rejected)?;
                if !access.grant.permits_turn(
                    &request.model,
                    request.request_id.0,
                    Some(&request.payload),
                    clock_ms().ok_or(ProviderError::Rejected)?,
                ) {
                    return Err(ProviderError::Rejected);
                }
                (Arc::new(key), Some(access.grant.output))
            }
        };
        let body = open_ai::Request {
            model: request.model.model.to_string(),
            messages: vec![RequestMessage::User {
                content: MessageContent::Plain(prompt.to_owned()),
            }],
            stream: true,
            stream_options: Some(StreamOptions {
                include_usage: true,
            }),
            max_completion_tokens: None,
            max_tokens,
            stop: vec![],
            temperature: None,
            tool_choice: None,
            parallel_tool_calls: None,
            tools: vec![],
            prompt_cache_key: None,
            reasoning_effort: None,
            service_tier: None,
        };
        let response = open_ai::stream_chat_completion(
            self.client.as_ref(),
            self.name,
            self.endpoint,
            &credential,
            &Default::default(),
            &body,
        )
        .await;
        if handle.is_aborted() {
            return self.event(request, StreamEventKind::Cancelled);
        }
        let mut stream = response.map_err(map_request_error)?;
        let mut usage = None;
        let mut done = false;
        loop {
            let item = stream.next().await;
            if handle.is_aborted() {
                if let Ok(mut events) = self.events.lock() {
                    events.clear();
                }
                self.event(request, StreamEventKind::Cancelled)?;
                return Ok(());
            }
            let Some(item) = item else { break };
            match item.map_err(map_request_error)? {
                ChatCompletionStreamEvent::Done => {
                    done = true;
                    break;
                }
                ChatCompletionStreamEvent::Data(raw) => {
                    if raw.get().len() > MAX_EVENT_BYTES {
                        if let Ok(mut events) = self.events.lock() {
                            events.clear();
                        }
                        return Err(ProviderError::Transport);
                    }
                    let value: Value =
                        serde_json::from_str(raw.get()).map_err(|_| ProviderError::Transport)?;
                    if let Some(content) = value
                        .pointer("/choices/0/delta/content")
                        .and_then(Value::as_str)
                    {
                        self.event(request, StreamEventKind::Chunk(content.as_bytes().to_vec()))?;
                    }
                    if let Some(reported) = value.get("usage").and_then(parse_usage) {
                        usage = Some(reported.clone());
                        self.event(
                            request,
                            StreamEventKind::Usage {
                                usage: reported,
                                source: TokenSource::Reported,
                                completeness: UsageCompleteness::Final,
                            },
                        )?;
                    }
                }
            }
        }
        if !done {
            if let Ok(mut events) = self.events.lock() {
                events.clear();
            }
            return Err(ProviderError::UnknownOutcome);
        }
        self.event(
            request,
            StreamEventKind::Completed {
                usage: usage.clone().unwrap_or_default(),
                source: if usage.is_some() {
                    TokenSource::Reported
                } else {
                    TokenSource::Unknown
                },
                timing: None,
            },
        )
    }

    fn async_failure(&self, request: &ProviderRequest, error: ProviderError) {
        let kind = match error {
            ProviderError::Rejected => StreamEventKind::Failed {
                usage: TokenUsage::default(),
                source: TokenSource::Unknown,
            },
            ProviderError::Transport | ProviderError::UnknownOutcome => {
                StreamEventKind::OutcomeUnknown
            }
        };
        let _ = self.event(request, kind);
    }
}

impl fmt::Debug for OpenAiCompatibleProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OpenAiCompatibleProvider")
            .field("provider", &self.id)
            .field("endpoint", &self.endpoint)
            .field("credential", &"[REDACTED]")
            .finish()
    }
}

impl OpenAiCompatibleProvider {
    fn launch(
        &self,
        request: &ProviderRequest,
        turn: Option<ExplicitTurn>,
    ) -> Result<(), ProviderError> {
        if !self.fixture && turn.is_none() {
            return Err(ProviderError::Rejected);
        }
        if self.sink.is_some() {
            let worker = self.clone();
            let request = request.clone();
            let attempt = request.attempt_id;
            let (handle, registration) = AbortHandle::new_pair();
            let mut active = self.active.lock().map_err(|_| ProviderError::Transport)?;
            if active.contains_key(&attempt) {
                return Err(ProviderError::Rejected);
            }
            active.insert(attempt, handle.clone());
            std::thread::Builder::new()
                .name("orbit-provider-stream".to_owned())
                .spawn(move || {
                    let stream = worker.start_stream(&request, &handle, turn);
                    let result = block_on(Abortable::new(stream, registration));
                    if let Ok(mut active) = worker.active.lock() {
                        active.remove(&attempt);
                    }
                    let result = result
                        .unwrap_or_else(|_| worker.event(&request, StreamEventKind::Cancelled));
                    if let Err(error) = result {
                        worker.async_failure(&request, error);
                    }
                })
                .map_err(|_| {
                    active.remove(&attempt);
                    ProviderError::Transport
                })?;
            Ok(())
        } else {
            let (handle, _) = AbortHandle::new_pair();
            block_on(self.start_stream(request, &handle, turn))
        }
    }
}

impl ProviderAdapter for OpenAiCompatibleProvider {
    #[cfg(windows)]
    fn authorization_fingerprint(&self) -> Option<[u8; 32]> {
        match &self.credential {
            ProviderCredential::Direct(_) => None,
            ProviderCredential::Live(access) => Some(access.grant.fingerprint),
        }
    }

    #[cfg(windows)]
    fn permits_turn(
        &self,
        model: &orbit_models::ModelKey,
        next: u64,
        explicit: bool,
        prompt: Option<&[u8]>,
    ) -> bool {
        match &self.credential {
            ProviderCredential::Direct(_) => self.fixture,
            ProviderCredential::Live(access) => {
                explicit
                    && clock_ms()
                        .is_some_and(|now| access.grant.permits_turn(model, next, prompt, now))
                    && access.credential().is_some()
            }
        }
    }

    fn provider(&self) -> ProviderId {
        self.id
    }

    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
        self.launch(request, None)
    }

    fn start_explicit(
        &mut self,
        request: &ProviderRequest,
        turn: ExplicitTurn,
    ) -> Result<(), ProviderError> {
        self.launch(request, Some(turn))
    }

    fn cancel(&mut self, attempt: AttemptId) -> Result<(), ProviderError> {
        let active = self.active.lock().map_err(|_| ProviderError::Transport)?;
        if let Some(handle) = active.get(&attempt) {
            handle.abort();
        }
        Ok(())
    }

    fn drain_events(&mut self) -> Vec<StreamEvent> {
        self.events
            .lock()
            .map(|mut events| std::mem::take(&mut *events))
            .unwrap_or_default()
    }

    fn set_event_sink(
        &mut self,
        sink: Option<Arc<dyn Fn(crate::gateway::ProviderSignal) + Send + Sync>>,
    ) {
        self.sink = sink;
    }
}

pub struct GroqProvider(OpenAiCompatibleProvider);

impl GroqProvider {
    pub fn new(
        client: Arc<dyn HttpClient>,
        credential: impl Into<String>,
    ) -> Result<Self, ProviderConfigError> {
        Ok(Self(OpenAiCompatibleProvider::new(
            ProviderId::Groq,
            "groq",
            "https://api.groq.com/openai/v1",
            client,
            credential,
        )?))
    }
}

impl fmt::Debug for GroqProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl ProviderAdapter for GroqProvider {
    fn provider(&self) -> ProviderId {
        self.0.provider()
    }

    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
        self.0.start(request)
    }

    fn cancel(&mut self, attempt: AttemptId) -> Result<(), ProviderError> {
        self.0.cancel(attempt)
    }

    fn drain_events(&mut self) -> Vec<StreamEvent> {
        self.0.drain_events()
    }

    fn set_event_sink(
        &mut self,
        sink: Option<Arc<dyn Fn(crate::gateway::ProviderSignal) + Send + Sync>>,
    ) {
        self.0.set_event_sink(sink);
    }
}

pub struct OpenRouterProvider(OpenAiCompatibleProvider);

impl OpenRouterProvider {
    pub fn new(
        client: Arc<dyn HttpClient>,
        credential: impl Into<String>,
    ) -> Result<Self, ProviderConfigError> {
        Ok(Self(OpenAiCompatibleProvider::new(
            ProviderId::OpenRouter,
            "openrouter",
            "https://openrouter.ai/api/v1",
            client,
            credential,
        )?))
    }
}

impl fmt::Debug for OpenRouterProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl ProviderAdapter for OpenRouterProvider {
    fn provider(&self) -> ProviderId {
        self.0.provider()
    }

    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
        self.0.start(request)
    }

    fn cancel(&mut self, attempt: AttemptId) -> Result<(), ProviderError> {
        self.0.cancel(attempt)
    }

    fn drain_events(&mut self) -> Vec<StreamEvent> {
        self.0.drain_events()
    }

    fn set_event_sink(
        &mut self,
        sink: Option<Arc<dyn Fn(crate::gateway::ProviderSignal) + Send + Sync>>,
    ) {
        self.0.set_event_sink(sink);
    }
}

fn parse_usage(value: &Value) -> Option<TokenUsage> {
    Some(TokenUsage {
        input_tokens: value.get("prompt_tokens").and_then(Value::as_u64),
        output_tokens: value.get("completion_tokens").and_then(Value::as_u64),
        total_tokens: value.get("total_tokens").and_then(Value::as_u64),
        cached_input_tokens: value
            .pointer("/prompt_tokens_details/cached_tokens")
            .and_then(Value::as_u64),
        reasoning_tokens: value
            .pointer("/completion_tokens_details/reasoning_tokens")
            .and_then(Value::as_u64),
    })
}

fn map_request_error(error: open_ai::RequestError) -> ProviderError {
    match error {
        open_ai::RequestError::HttpResponseError { status_code, .. }
            if status_code.is_client_error() =>
        {
            ProviderError::Rejected
        }
        open_ai::RequestError::HttpResponseError { .. }
        | open_ai::RequestError::HttpSend { .. }
        | open_ai::RequestError::ReadResponse { .. }
        | open_ai::RequestError::Other(_) => ProviderError::Transport,
        open_ai::RequestError::SerializeRequest { .. }
        | open_ai::RequestError::BuildRequestBody { .. }
        | open_ai::RequestError::DeserializeResponse { .. } => ProviderError::Rejected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NetworkAttemptId;
    use futures::AsyncReadExt;
    use orbit_models::{ModelKey, RequestId};
    use std::sync::{Barrier, Mutex};

    #[test]
    fn registration_rejects_ambiguous_or_unverified_models() {
        let model = crate::worker::tests::verified_model();
        let validate =
            |models: &[orbit_models::ModelRecord]| validate_registration(ProviderId::Groq, models);
        assert!(validate(&[]).is_err());
        assert!(validate(&[model.clone(), model.clone()]).is_err());
        let mut invalid = model.clone();
        invalid.cost = orbit_models::CostClassification::Paid;
        assert!(validate(&[model.clone(), invalid]).is_err());
        let mut stale = model;
        stale.cost_freshness = orbit_models::EvidenceFreshness::Stale;
        assert!(validate(&[stale]).is_err());
    }

    struct FixtureClient {
        body: String,
        seen: Arc<Mutex<Option<(String, String, bool, Duration, String)>>>,
    }

    struct GateClient {
        body: String,
        entered: Arc<Barrier>,
        release: Arc<Barrier>,
    }

    impl HttpClient for GateClient {
        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }

        fn proxy(&self) -> Option<&Url> {
            None
        }

        fn send(
            &self,
            _request: Request<AsyncBody>,
        ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
            let body = self.body.clone();
            let entered = Arc::clone(&self.entered);
            let release = Arc::clone(&self.release);
            Box::pin(async move {
                entered.wait();
                release.wait();
                Ok(Response::builder()
                    .status(200)
                    .body(AsyncBody::from(body))?)
            })
        }
    }

    impl HttpClient for FixtureClient {
        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }

        fn proxy(&self) -> Option<&Url> {
            None
        }

        fn send(
            &self,
            request: Request<AsyncBody>,
        ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
            let authorization = request
                .headers()
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_owned();
            let no_redirect = request
                .extensions()
                .get::<RedirectPolicy>()
                .is_some_and(|policy| *policy == RedirectPolicy::NoFollow);
            let timeout = request
                .extensions()
                .get::<RequestTimeout>()
                .map_or(Duration::ZERO, |value| value.0);
            let seen = Arc::clone(&self.seen);
            let body = self.body.clone();
            Box::pin(async move {
                let destination = request.uri().to_string();
                let mut request_body = request.into_body();
                let mut bytes = Vec::new();
                request_body.read_to_end(&mut bytes).await?;
                let request_json = String::from_utf8(bytes)?;
                *seen.lock().unwrap() = Some((
                    authorization,
                    request_json,
                    no_redirect,
                    timeout,
                    destination,
                ));
                Ok(Response::builder()
                    .status(200)
                    .body(AsyncBody::from(body))?)
            })
        }
    }

    fn request() -> ProviderRequest {
        ProviderRequest {
            request_id: RequestId(1),
            attempt_id: AttemptId(2),
            network_attempt: NetworkAttemptId::new(3),
            model: ModelKey::new(ProviderId::Groq, "llama-3.3-70b-versatile").unwrap(),
            payload: "xin 🌍".as_bytes().to_vec(),
            zero_cost_lock: true,
        }
    }

    #[test]
    #[cfg(windows)]
    fn live_grant_is_single_request_scoped_and_fail_closed() {
        use sha2::{Digest, Sha256};
        let mut req = request();
        let mut data = serde_json::json!({
            "provider":"groq","model":req.model.model.as_str(),"api_key":"test-only",
            "credential_reference":"scope",
            "verified_at_ms":100,"expires_at_ms":200,"request_id":1,
            "access_authorized":true,"terms_allowed":true,"verified_free":true,"available":true,
            "chat":true,"dispatch_authorized":true,"remaining_requests":1,"remaining_tokens":8192,
            "context_limit":8192,"output_limit":1024,"prompt_sha256":format!("{:x}",Sha256::digest(&req.payload))
        });
        let legacy = |target: &str, raw: &str, next| {
            LiveGrant::parse(ProviderId::Groq, target.into(), raw, next, 101, || {
                panic!("legacy grants must not read the stored key")
            })
        };
        let parse = |d: &Value| legacy("scope", &d.to_string(), 1);
        let (grant, _, record) = parse(&data).unwrap();
        assert!(!format!("{record:?}").contains("test-only"));
        let raw = data.to_string();
        assert!(legacy("other-profile", &raw, 1).is_none());
        let permits = |req: &ProviderRequest, now| {
            grant.permits_turn(&req.model, req.request_id.0, Some(&req.payload), now)
        };
        assert!(permits(&req, 101));
        assert!(!permits(&req, 200));
        req.payload.push(0);
        assert!(!permits(&req, 101));
        assert!(legacy("scope", &raw, 2).is_none());
        let changed = format!("{raw} ");
        let access = LiveAccess {
            grant,
            reload: Box::new(move || legacy("scope", &changed, 1)),
        };
        assert!(access.credential().is_none());
        for key in data.as_object().unwrap().keys() {
            let mut invalid = data.clone();
            invalid.as_object_mut().unwrap().remove(key);
            assert!(parse(&invalid).is_none(), "{key}");
        }
        for key in [
            "access_authorized",
            "terms_allowed",
            "verified_free",
            "available",
            "chat",
            "dispatch_authorized",
        ] {
            let mut invalid = data.clone();
            invalid[key] = Value::Bool(false);
            assert!(parse(&invalid).is_none());
        }
        for key in [
            "remaining_tokens",
            "remaining_requests",
            "output_limit",
            "context_limit",
            "expires_at_ms",
        ] {
            let mut invalid = data.clone();
            invalid[key] = 0.into();
            assert!(parse(&invalid).is_none());
        }
        data["provider"] = "openrouter".into();
        let router = |d: &Value| {
            LiveGrant::parse(
                ProviderId::OpenRouter,
                "scope".into(),
                &d.to_string(),
                1,
                101,
                || None,
            )
        };
        assert!(router(&data).is_none());
        data["model"] = "synthetic/model:free".into();
        assert!(router(&data).is_some());
        data["model"] = "synthetic/model:online:free".into();
        assert!(router(&data).is_none());
    }

    #[cfg(windows)]
    fn stored_evidence(now: u64) -> Value {
        use sha2::{Digest, Sha256};
        serde_json::json!({
            "kind": "orbit.provider-evidence.v1",
            "provider": "groq", "model": "worker-model", "credential_reference": "scope",
            "credential_sha256": format!("{:x}", Sha256::digest(b"test-only")),
            "verified_at_ms": now, "expires_at_ms": now + 300_000,
            "quota_after_request_id": 0, "remaining_requests": 1, "remaining_tokens": 8192,
            "context_limit": 8192, "output_limit": 1024, "chat": true,
            "access_authorized": true, "terms_allowed": true, "verified_free": true,
            "available": true, "dispatch_authorized": true
        })
    }

    #[cfg(windows)]
    #[test]
    fn stored_key_requires_separate_current_authorized_evidence() {
        let evidence = stored_evidence(100);
        let parse = |data: &Value, target: &str, next, now, key: Option<&str>| {
            LiveGrant::parse(
                ProviderId::Groq,
                target.into(),
                &data.to_string(),
                next,
                now,
                || key.map(str::to_owned),
            )
        };
        let key = Some("test-only");
        let valid = |data: &Value| parse(data, "scope", 1, 101, key);
        let (grant, _, record) = valid(&evidence).unwrap();
        assert!(!format!("{record:?}").contains("test-only"));
        assert!(grant.permits_turn(&record.key, 1, Some(b"selected prompt"), 101));
        assert!(!grant.permits_turn(&record.key, 1, Some(&[0; 6913]), 101));
        assert!(!grant.permits_turn(&record.key, 2, None, 101));
        assert!(!grant.permits_turn(&record.key, 1, None, 300_100));
        assert!(parse(&evidence, "other", 1, 101, key).is_none());
        assert!(parse(&evidence, "scope", 2, 101, key).is_none());
        assert!(parse(&evidence, "scope", 1, 99, key).is_none());
        assert!(parse(&evidence, "scope", 1, 101, None).is_none());
        assert!(parse(&evidence, "scope", 1, 101, Some("rotated")).is_none());
        for field in evidence.as_object().unwrap().keys() {
            let mut data = evidence.clone();
            data.as_object_mut().unwrap().remove(field);
            assert!(valid(&data).is_none(), "{field}");
        }
        for (field, value) in [
            ("dispatch_authorized", Value::Bool(false)),
            ("verified_free", Value::Bool(false)),
            ("remaining_tokens", 8191.into()),
            ("remaining_requests", 0.into()),
            ("expires_at_ms", 300_101.into()),
            ("quota_after_request_id", u64::MAX.into()),
            ("api_key", "test-only".into()),
            ("request_id", 1.into()),
            ("prompt_sha256", "override".into()),
            ("kind", "discovery".into()),
        ] {
            let mut data = evidence.clone();
            data[field] = value;
            assert!(valid(&data).is_none(), "{field}");
        }
    }

    #[test]
    fn missing_grant_never_reaches_http() {
        let seen = Arc::new(Mutex::new(None));
        let client = Arc::new(FixtureClient {
            body: String::new(),
            seen: seen.clone(),
        });
        let mut provider = GroqProvider::new(client, "synthetic").unwrap();
        assert!(matches!(
            provider.start(&request()),
            Err(ProviderError::Rejected)
        ));
        assert!(seen.lock().unwrap().is_none());
    }

    #[cfg(windows)]
    #[test]
    fn stored_key_dispatch_rechecks_authorization_at_the_durable_boundary() {
        use crate::{AgentMode, AgentSessionDriver, RuntimeCommand, RuntimeCommandResult};
        for revoke in [false, true] {
            let path = std::env::temp_dir().join(format!(
                "orbit-evidence-{}-{}-{revoke}.sqlite",
                std::process::id(),
                clock_ms().unwrap()
            ));
            assert!(!path.exists());
            let store = Arc::new(orbit_store::OrbitStore::open(&path).unwrap());
            let seen = Arc::new(Mutex::new(None));
            let transport = Arc::new(FixtureClient {
                body: "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: [DONE]\n\n"
                    .into(),
                seen: seen.clone(),
            });
            let evidence = stored_evidence(clock_ms().unwrap()).to_string();
            let observed = store.clone();
            let reload = move || {
                let rows = observed.requests().unwrap();
                let revoked = revoke
                    && rows.iter().any(|row| {
                        row.dispatch_authorized && row.lifecycle == "DispatchBoundaryEntered"
                    });
                LiveGrant::parse(
                    ProviderId::Groq,
                    "scope".into(),
                    &evidence,
                    1,
                    clock_ms()?,
                    || Some(if revoked { "rotated" } else { "test-only" }.to_owned()),
                )
            };
            let (mut adapter, records) =
                verified_adapter(transport, reload().unwrap(), Box::new(reload)).unwrap();
            let model = records[0].key.clone();
            assert!(!adapter.permits_turn(&model, 1, false, Some(b"local only")));
            let mut unbound = request();
            unbound.model = model.clone();
            assert_eq!(adapter.start(&unbound), Err(ProviderError::Rejected));
            let mut driver = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
            driver.register_provider(adapter).unwrap();
            driver
                .register_model(records.into_iter().next().unwrap())
                .unwrap();
            let RuntimeCommandResult::SessionCreated { session_id } = driver
                .execute(RuntimeCommand::CreateSession {
                    mode: AgentMode::Agent,
                })
                .unwrap()
            else {
                panic!("missing session")
            };
            driver
                .execute(RuntimeCommand::PreferModel {
                    session_id,
                    model: Some(model.clone()),
                })
                .unwrap();
            let RuntimeCommandResult::PromptAccepted { turn_id, .. } = driver
                .execute(RuntimeCommand::SubmitPrompt {
                    session_id: Some(session_id),
                    prompt: "selected synthetic prompt".into(),
                    now_ms: 1,
                })
                .unwrap()
            else {
                panic!("missing turn")
            };
            assert!(!format!("{:?}", driver.read_model()).contains("test-only"));
            assert!(seen.lock().unwrap().is_none());
            assert!(store.requests().unwrap().is_empty());
            let result = driver.execute(RuntimeCommand::DispatchTurn {
                session_id,
                turn_id,
                model,
                now_ms: 2,
            });
            let rows = store.requests().unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].request_id, 1);
            assert_eq!(rows[0].turn_id, turn_id.0);
            assert!(rows[0].dispatch_authorized);
            assert!(driver.read_model().models.is_empty());
            let sent = seen.lock().unwrap().take();
            if revoke {
                assert!(matches!(
                    result,
                    Err(crate::RuntimeError::Gateway(crate::GatewayError::Provider(
                        ProviderError::Rejected
                    )))
                ));
                assert!(sent.is_none());
            } else {
                assert!(matches!(
                    result.unwrap(),
                    RuntimeCommandResult::TaskStarted { .. }
                ));
                let (_, body, ..) = sent.unwrap();
                assert!(body.contains("selected synthetic prompt"));
                assert!(!body.contains("test-only"));
            }
            drop(driver);
            drop(store);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn groq_fixture_streams_unicode_usage_and_redacts_credential() {
        let seen = Arc::new(Mutex::new(None));
        let client = Arc::new(FixtureClient {
            body: concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"Xin \"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"chào 🌍\"}}]}\n\n",
                "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":2,\"completion_tokens\":3,\"total_tokens\":5}}\n\n",
                "data: [DONE]\n\n"
            )
            .to_owned(),
            seen: Arc::clone(&seen),
        });
        let mut provider = GroqProvider::new(client, "sk-test-secret").unwrap();
        provider.0.fixture = true;
        provider.start(&request()).unwrap();
        let events = provider.drain_events();
        let chunks: Vec<_> = events
            .iter()
            .filter_map(|event| match &event.kind {
                StreamEventKind::Chunk(bytes) => Some(bytes.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(String::from_utf8(chunks).unwrap(), "Xin chào 🌍");
        assert!(events.iter().any(|event| matches!(
            event.kind,
            StreamEventKind::Completed {
                source: TokenSource::Reported,
                ..
            }
        )));
        let captured = seen.lock().unwrap().clone().unwrap();
        assert_eq!(captured.0, "Bearer sk-test-secret");
        assert!(captured.1.contains("xin 🌍"));
        assert!(captured.2);
        assert_eq!(captured.3, REQUEST_TIMEOUT);
        assert!(!format!("{provider:?}").contains("sk-test-secret"));
    }

    #[test]
    fn durable_worker_dispatches_selected_turn_through_groq_adapter() {
        use crate::{
            AgentMode, AgentRuntimeWorker, RuntimeCommand, RuntimeCommandResult,
            RuntimeWorkerConfig,
        };
        let path = std::env::temp_dir().join(format!(
            "orbit-provider-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let store = Arc::new(orbit_store::OrbitStore::open(&path).unwrap());
        let seen = Arc::new(Mutex::new(None));
        let transport = Arc::new(FixtureClient {
            body: "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: [DONE]\n\n"
                .to_owned(),
            seen: seen.clone(),
        });
        let model = crate::worker::tests::verified_model();
        let mut worker = AgentRuntimeWorker::start_default_with_provider_config(
            store.clone(),
            RuntimeWorkerConfig::default(),
            transport,
            [(ProviderId::Groq, "test-only".into(), vec![model.clone()])],
        )
        .unwrap();
        let client = worker.client();
        let session_id = client.create_session(AgentMode::Agent).unwrap();
        client
            .execute(RuntimeCommand::PreferModel {
                session_id,
                model: Some(model.key.clone()),
            })
            .unwrap();
        let RuntimeCommandResult::PromptAccepted { turn_id, .. } = client
            .submit_prompt(Some(session_id), "synthetic".into(), 1)
            .unwrap()
        else {
            panic!("missing turn")
        };
        assert!(seen.lock().unwrap().is_none());
        client
            .execute(RuntimeCommand::DispatchTurn {
                session_id,
                turn_id,
                model: model.key,
                now_ms: 2,
            })
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let snapshot = client.inspect().unwrap();
            if snapshot.request_lifecycle == Some(orbit_models::RequestLifecycle::Completed) {
                assert_eq!(snapshot.sessions[0].turns[0].response, "ok");
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "{:?}",
                snapshot.request_lifecycle
            );
            client.wait_for_events(Duration::from_millis(50)).unwrap();
        }
        let captured = seen.lock().unwrap().clone().unwrap();
        assert_eq!(
            captured.4,
            "https://api.groq.com/openai/v1/chat/completions"
        );
        assert!(captured.1.contains("synthetic"));
        worker.shutdown().unwrap();
        assert_eq!(store.turns(session_id.0).unwrap()[0].response, "ok");
        drop(worker);
        drop(store);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn provider_rejects_without_zero_cost_lock_and_without_done_marker() {
        let seen = Arc::new(Mutex::new(None));
        let client = Arc::new(FixtureClient {
            body: "data: {\"choices\":[]}\n\n".to_owned(),
            seen,
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
        provider.0.fixture = true;
        let mut blocked = request();
        blocked.zero_cost_lock = false;
        assert_eq!(provider.start(&blocked), Err(ProviderError::Rejected));
        let mut missing_done = request();
        missing_done.zero_cost_lock = true;
        assert_eq!(
            provider.start(&missing_done),
            Err(ProviderError::UnknownOutcome)
        );
        assert!(provider.drain_events().is_empty());
    }

    #[test]
    fn openrouter_credential_and_destination_are_provider_scoped() {
        let error = OpenRouterProvider::new(Arc::new(http_client::BlockedHttpClient::new()), "")
            .unwrap_err();
        assert_eq!(error, ProviderConfigError::EmptyCredential);
        let provider = OpenRouterProvider::new(
            Arc::new(http_client::BlockedHttpClient::new()),
            "or-test-secret",
        )
        .unwrap();
        assert_eq!(provider.provider(), ProviderId::OpenRouter);
        assert!(!format!("{provider:?}").contains("or-test-secret"));
    }

    #[test]
    fn provider_sink_delivers_stream_events_from_background_transport() {
        let seen = Arc::new(Mutex::new(None));
        let client = Arc::new(FixtureClient {
            body: "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: [DONE]\n\n"
                .to_owned(),
            seen,
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
        provider.0.fixture = true;
        let (sender, receiver) = std::sync::mpsc::channel();
        provider.set_event_sink(Some(Arc::new(move |signal| {
            sender.send(signal).unwrap();
        })));
        provider.start(&request()).unwrap();
        let mut events = Vec::new();
        while events.len() < 2 {
            events.push(receiver.recv_timeout(Duration::from_secs(1)).unwrap());
        }
        assert!(matches!(
            events[0],
            crate::gateway::ProviderSignal::Event(_)
        ));
        assert!(matches!(
            events[1],
            crate::gateway::ProviderSignal::Event(_)
        ));
    }

    #[test]
    fn provider_error_statuses_are_classified_without_body_or_credential_output() {
        for status in [401, 403, 429, 500] {
            let error = open_ai::RequestError::HttpResponseError {
                provider: "fixture".to_owned(),
                status_code: http_client::http::StatusCode::from_u16(status).unwrap(),
                body: "fixture-secret-body".to_owned(),
                headers: Box::new(http_client::http::HeaderMap::new()),
            };
            let classification = map_request_error(error);
            if status < 500 {
                assert_eq!(classification, ProviderError::Rejected);
            } else {
                assert_eq!(classification, ProviderError::Transport);
            }
        }
    }

    struct PendingClient {
        wait_for_body: bool,
        entered: std::sync::mpsc::Sender<()>,
        dropped: std::sync::mpsc::Sender<()>,
    }

    struct DropSignal(std::sync::mpsc::Sender<()>);

    impl Drop for DropSignal {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    impl HttpClient for PendingClient {
        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }

        fn proxy(&self) -> Option<&Url> {
            None
        }

        fn send(
            &self,
            _request: Request<AsyncBody>,
        ) -> futures::future::BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
            let wait_for_body = self.wait_for_body;
            let entered = self.entered.clone();
            let dropped = self.dropped.clone();
            Box::pin(async move {
                let guard = DropSignal(dropped);
                if !wait_for_body {
                    entered.send(()).unwrap();
                    return futures::future::pending().await;
                }
                let stream = futures::stream::once(async move {
                    let _guard = guard;
                    entered.send(()).unwrap();
                    futures::future::pending::<std::io::Result<Vec<u8>>>().await
                });
                Ok(Response::builder()
                    .status(200)
                    .body(AsyncBody::from_reader(
                        futures::TryStreamExt::into_async_read(Box::pin(stream)),
                    ))?)
            })
        }
    }

    fn assert_cancel_pending(wait_for_body: bool) {
        let (entered, started) = std::sync::mpsc::channel();
        let (dropped, released) = std::sync::mpsc::channel();
        let client = Arc::new(PendingClient {
            wait_for_body,
            entered,
            dropped,
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
        provider.0.fixture = true;
        let (sender, signals) = std::sync::mpsc::channel();
        provider.set_event_sink(Some(Arc::new(move |signal| {
            sender.send(signal).unwrap();
        })));
        let timeout = Duration::from_secs(2);
        let request = request();
        provider.start(&request).unwrap();
        started.recv_timeout(timeout).unwrap();
        provider.cancel(request.attempt_id).unwrap();
        provider.cancel(request.attempt_id).unwrap();
        released.recv_timeout(timeout).unwrap();
        assert!(matches!(
            signals.recv_timeout(timeout).unwrap(),
            crate::gateway::ProviderSignal::Event(StreamEvent {
                attempt_id,
                kind: StreamEventKind::Cancelled,
                ..
            }) if attempt_id == request.attempt_id
        ));
        assert!(provider.0.active.lock().unwrap().is_empty());
        assert!(signals.recv_timeout(Duration::from_millis(50)).is_err());
    }

    #[test]
    fn cancellation_drops_pending_http_response() {
        assert_cancel_pending(false);
    }

    #[test]
    fn cancellation_drops_pending_stream_read() {
        assert_cancel_pending(true);
    }

    #[test]
    fn cancellation_interrupts_background_stream_without_replay() {
        let entered = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let client = Arc::new(GateClient {
            body: "data: {\"choices\":[{\"delta\":{\"content\":\"late\"}}]}\n\ndata: [DONE]\n\n"
                .to_owned(),
            entered: Arc::clone(&entered),
            release: Arc::clone(&release),
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
        provider.0.fixture = true;
        let (sender, receiver) = std::sync::mpsc::channel();
        provider.set_event_sink(Some(Arc::new(move |signal| {
            sender.send(signal).unwrap();
        })));
        provider.start(&request()).unwrap();
        entered.wait();
        provider.cancel(AttemptId(2)).unwrap();
        release.wait();
        let signal = receiver.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(matches!(
            signal,
            crate::gateway::ProviderSignal::Event(StreamEvent {
                kind: StreamEventKind::Cancelled,
                ..
            })
        ));
        assert!(receiver.recv_timeout(Duration::from_millis(50)).is_err());
    }

    #[test]
    fn oversized_sse_event_and_unapproved_endpoint_fail_closed() {
        let seen = Arc::new(Mutex::new(None));
        let oversized = format!(
            "data: {{\"choices\":[],\"x\":\"{}\"}}\n\n",
            "x".repeat(MAX_EVENT_BYTES)
        );
        let client = Arc::new(FixtureClient {
            body: oversized,
            seen,
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
        provider.0.fixture = true;
        assert_eq!(provider.start(&request()), Err(ProviderError::Transport));
        assert!(provider.drain_events().is_empty());
        assert!(matches!(
            PolicyHttpClient::new(
                Arc::new(http_client::BlockedHttpClient::new()),
                "http://api.groq.com/openai/v1",
            ),
            Err(ProviderConfigError::InvalidEndpoint)
        ));
    }
}
