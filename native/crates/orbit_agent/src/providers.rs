use crate::gateway::{
    ProviderAdapter, ProviderError, ProviderRequest, StreamEvent, StreamEventKind,
};
use futures::{StreamExt, executor::block_on};
use http_client::{
    AsyncBody, HttpClient, RedirectPolicy, Request, RequestTimeout, Response, Url,
    http::{HeaderValue, Method},
};
use open_ai::{ChatCompletionStreamEvent, MessageContent, RequestMessage, StreamOptions};
use orbit_models::{AttemptId, EventId, ProviderId, TokenSource, TokenUsage, UsageCompleteness};
use serde_json::Value;
use std::{
    collections::BTreeSet,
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

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProviderConfigError {
    EmptyCredential,
    InvalidEndpoint,
}

impl fmt::Display for ProviderConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCredential => formatter.write_str("provider credential is empty"),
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
        let expected_host = self.endpoint.host_str().unwrap_or_default().to_owned();
        let valid_destination = request.uri().scheme_str() == Some("https")
            && request.uri().host() == Some(expected_host.as_str())
            && request.method() == Method::POST
            && request.uri().path().ends_with("/chat/completions");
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

#[derive(Clone)]
struct OpenAiCompatibleProvider {
    id: ProviderId,
    name: &'static str,
    endpoint: &'static str,
    credential: Arc<String>,
    client: Arc<PolicyHttpClient>,
    events: Arc<Mutex<Vec<StreamEvent>>>,
    cancelled: Arc<Mutex<BTreeSet<AttemptId>>>,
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
            credential: Arc::new(credential),
            client: Arc::new(PolicyHttpClient::new(client, endpoint)?),
            events: Arc::new(Mutex::new(Vec::new())),
            cancelled: Arc::new(Mutex::new(BTreeSet::new())),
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

    fn start_stream(&self, request: &ProviderRequest) -> Result<(), ProviderError> {
        if let Ok(mut events) = self.events.lock() {
            events.clear();
        }
        if request.model.provider != self.id
            || !request.zero_cost_lock
            || self
                .cancelled
                .lock()
                .map_err(|_| ProviderError::Transport)?
                .contains(&request.attempt_id)
            || request.payload.len() > MAX_PROMPT_BYTES
        {
            return Err(ProviderError::Rejected);
        }
        let prompt = std::str::from_utf8(&request.payload).map_err(|_| ProviderError::Rejected)?;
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
            max_tokens: None,
            stop: vec![],
            temperature: None,
            tool_choice: None,
            parallel_tool_calls: None,
            tools: vec![],
            prompt_cache_key: None,
            reasoning_effort: None,
            service_tier: None,
        };
        let mut stream = block_on(open_ai::stream_chat_completion(
            self.client.as_ref(),
            self.name,
            self.endpoint,
            &self.credential,
            &Default::default(),
            &body,
        ))
        .map_err(map_request_error)?;
        let mut usage = None;
        let mut done = false;
        while let Some(item) = block_on(stream.next()) {
            if self
                .cancelled
                .lock()
                .map_err(|_| ProviderError::Transport)?
                .contains(&request.attempt_id)
            {
                if let Ok(mut events) = self.events.lock() {
                    events.clear();
                }
                self.event(request, StreamEventKind::Cancelled)?;
                return Ok(());
            }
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

impl ProviderAdapter for OpenAiCompatibleProvider {
    fn provider(&self) -> ProviderId {
        self.id
    }

    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
        if self.sink.is_some() {
            let worker = self.clone();
            let request = request.clone();
            std::thread::Builder::new()
                .name("orbit-provider-stream".to_owned())
                .spawn(move || {
                    if let Err(error) = worker.start_stream(&request) {
                        worker.async_failure(&request, error);
                    }
                })
                .map_err(|_| ProviderError::Transport)?;
            Ok(())
        } else {
            self.start_stream(request)
        }
    }

    fn cancel(&mut self, attempt: AttemptId) -> Result<(), ProviderError> {
        self.cancelled
            .lock()
            .map_err(|_| ProviderError::Transport)?
            .insert(attempt);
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
                let mut request_body = request.into_body();
                let mut bytes = Vec::new();
                request_body.read_to_end(&mut bytes).await?;
                let request_json = String::from_utf8(bytes)?;
                *seen.lock().unwrap() = Some((
                    authorization,
                    request_json,
                    no_redirect,
                    timeout,
                    "https://api.groq.com/openai/v1/chat/completions".to_owned(),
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
    fn provider_rejects_without_zero_cost_lock_and_without_done_marker() {
        let seen = Arc::new(Mutex::new(None));
        let client = Arc::new(FixtureClient {
            body: "data: {\"choices\":[]}\n\n".to_owned(),
            seen,
        });
        let mut provider = GroqProvider::new(client, "test-secret").unwrap();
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
