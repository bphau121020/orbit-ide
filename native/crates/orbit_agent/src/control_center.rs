use crate::{
    AgentSessionId, GpuiRuntimeClient, RuntimeCommand, RuntimeReadModel,
    onboarding::ProviderManager,
};
use orbit_core::LocalFirstPolicy;
use orbit_models::{ModelRecord, ProviderId};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const MAX_REQUEST_BYTES: usize = 64 * 1024;
const MAX_BODY_BYTES: usize = 16 * 1024;
const SESSION_TTL: Duration = Duration::from_secs(30 * 60);
const LOGIN_TTL: Duration = Duration::from_secs(5 * 60);

#[derive(Debug)]
pub enum ControlCenterError {
    Bind(std::io::Error),
    Spawn(std::io::Error),
    Entropy,
}

impl std::fmt::Display for ControlCenterError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bind(error) => write!(formatter, "control center bind failed: {error}"),
            Self::Spawn(error) => write!(formatter, "control center thread failed: {error}"),
            Self::Entropy => formatter.write_str("secure random source unavailable"),
        }
    }
}

impl std::error::Error for ControlCenterError {}

pub struct ControlCenterLaunch {
    pub url: String,
    pub login_code: String,
}

pub struct ControlCenterServer {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

struct Dashboard {
    runtime: GpuiRuntimeClient,
    providers: Option<Arc<ProviderManager>>,
}

impl ControlCenterServer {
    pub fn start(
        runtime: GpuiRuntimeClient,
    ) -> Result<(Self, ControlCenterLaunch), ControlCenterError> {
        let providers = runtime.provider_manager();
        Self::serve(Dashboard { runtime, providers })
    }

    fn serve(dashboard: Dashboard) -> Result<(Self, ControlCenterLaunch), ControlCenterError> {
        let mut state = SessionState::new()?;
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(ControlCenterError::Bind)?;
        listener
            .set_nonblocking(true)
            .map_err(ControlCenterError::Bind)?;
        let host = listener
            .local_addr()
            .map_err(ControlCenterError::Bind)?
            .to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let launch = ControlCenterLaunch {
            url: format!("http://{host}/"),
            login_code: state.login_code.clone(),
        };
        let join = thread::Builder::new()
            .name("orbit-control-center".to_owned())
            .spawn(move || {
                while !thread_stop.load(Ordering::Acquire) && state.expires > Instant::now() {
                    match listener.accept() {
                        Ok((mut stream, peer)) if peer.ip().is_loopback() => {
                            let _ = handle_connection(
                                &mut stream,
                                &host,
                                &mut state,
                                &dashboard,
                                &thread_stop,
                            );
                        }
                        Ok(_) => continue,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::park_timeout(Duration::from_millis(35));
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(ControlCenterError::Spawn)?;
        Ok((
            Self {
                stop,
                join: Some(join),
            },
            launch,
        ))
    }
}

impl Drop for ControlCenterServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            join.thread().unpark();
            let _ = join.join();
        }
    }
}

fn random_bytes<const N: usize>() -> Result<[u8; N], ControlCenterError> {
    let mut bytes = [0_u8; N];
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Security::Cryptography::{
            BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
        };
        BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
            .ok()
            .map_err(|_| ControlCenterError::Entropy)?;
    }
    #[cfg(unix)]
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|_| ControlCenterError::Entropy)?;
    #[cfg(not(any(windows, unix)))]
    return Err(ControlCenterError::Entropy);
    Ok(bytes)
}

fn random_token() -> Result<String, ControlCenterError> {
    use std::fmt::Write;
    let mut token = String::with_capacity(64);
    for byte in random_bytes::<32>()? {
        write!(token, "{byte:02x}").map_err(|_| ControlCenterError::Entropy)?;
    }
    Ok(token)
}

struct SessionState {
    login_code: String,
    attempts: u8,
    expires: Instant,
    session: Option<(String, String)>,
    sequence: u64,
}

impl SessionState {
    fn new() -> Result<Self, ControlCenterError> {
        let number = loop {
            let value = u32::from_le_bytes(random_bytes()?);
            if value < 4_294_000_000 {
                break value % 1_000_000;
            }
        };
        Ok(Self {
            login_code: format!("{number:06}"),
            attempts: 5,
            expires: Instant::now() + LOGIN_TTL,
            session: None,
            sequence: 0,
        })
    }

    fn create_session(&mut self, code: &str) -> Option<(&str, &str)> {
        if self.expires <= Instant::now() || self.attempts == 0 || self.session.is_some() {
            return None;
        }
        self.attempts -= 1;
        if code != self.login_code {
            return None;
        }
        self.login_code.clear();
        self.attempts = 0;
        self.session = Some((random_token().ok()?, random_token().ok()?));
        self.expires = Instant::now() + SESSION_TTL;
        self.session
            .as_ref()
            .map(|(token, csrf)| (token.as_str(), csrf.as_str()))
    }

    fn authorized(&mut self, request: &HttpRequest) -> bool {
        let Some((token, csrf)) = &self.session else {
            return false;
        };
        let mut cookies = request
            .header("cookie")
            .unwrap_or_default()
            .split(';')
            .filter_map(|c| c.trim().strip_prefix("orbit_session="));
        if self.expires <= Instant::now()
            || cookies.next() != Some(token)
            || cookies.next().is_some()
            || request.header("x-orbit-csrf") != Some(csrf)
        {
            return false;
        }
        if request.method == "POST" {
            let Some(next) = self.sequence.checked_add(1) else {
                return false;
            };
            if request
                .header("x-orbit-sequence")
                .and_then(|s| s.parse::<u64>().ok())
                != Some(next)
            {
                return false;
            }
            self.sequence = next;
        }
        true
    }
}

struct HttpRequest {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

impl HttpRequest {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

fn handle_connection(
    stream: &mut TcpStream,
    host: &str,
    state: &mut SessionState,
    dashboard: &Dashboard,
    stop: &AtomicBool,
) -> std::io::Result<()> {
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let request = match read_request(stream, stop) {
        Ok(request) => request,
        Err(status) => {
            write_json(stream, status, json!({"error":status.1}), &[])?;
            stream.shutdown(std::net::Shutdown::Write)?;
            if status.0 == 413 {
                stream.set_nonblocking(true)?;
                let _ = std::io::copy(
                    &mut stream.take(MAX_REQUEST_BYTES as u64),
                    &mut std::io::sink(),
                );
            }
            return Ok(());
        }
    };
    let reject = |stream: &mut TcpStream, status| {
        write_json(stream, status, json!({"error":"Request refused"}), &[])
    };
    if request.header("host") != Some(host) {
        return reject(stream, (400, "invalid host"));
    }
    let post = request.method == "POST";
    if request
        .header("origin")
        .map_or(post, |origin| origin != format!("http://{host}"))
        || request
            .header("sec-fetch-site")
            .is_some_and(|site| !matches!(site, "same-origin" | "none"))
    {
        return reject(stream, (403, "origin rejected"));
    }
    if post && request.header("content-type") != Some("application/json") {
        return reject(stream, (415, "expected JSON"));
    }
    if stop.load(Ordering::Acquire) {
        return reject(stream, (503, "closed"));
    }
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") => {
            return write_response(
                stream,
                (200, "ok"),
                "text/html; charset=utf-8",
                include_str!("control_center.html"),
                &[],
            );
        }
        ("GET", "/app.js") => {
            return write_response(
                stream,
                (200, "ok"),
                "text/javascript; charset=utf-8",
                include_str!("control_center.js"),
                &[],
            );
        }
        ("GET", "/app.css") => {
            return write_response(
                stream,
                (200, "ok"),
                "text/css; charset=utf-8",
                include_str!("control_center.css"),
                &[],
            );
        }
        ("POST", "/api/session") => {
            let body = serde_json::from_slice::<Value>(&request.body).unwrap_or_default();
            let Some((token, csrf)) =
                state.create_session(body["code"].as_str().unwrap_or_default())
            else {
                return write_json(
                    stream,
                    (401, "unauthorized"),
                    json!({"error":"Invalid or expired code. Open Control Center again in Orbit for a new code."}),
                    &[],
                );
            };
            return write_json(
                stream,
                (200, "ok"),
                json!({"csrf":csrf,"expires_in":SESSION_TTL.as_secs()}),
                &[format!(
                    "orbit_session={token}; HttpOnly; SameSite=Strict; Path=/api/; Max-Age={}",
                    SESSION_TTL.as_secs()
                )],
            );
        }
        ("GET" | "POST", _) => {}
        _ => return reject(stream, (405, "method not allowed")),
    }
    if !state.authorized(&request) {
        return reject(stream, (401, "unauthorized"));
    }
    if post && request.path == "/api/logout" {
        state.session = None;
        state.expires = Instant::now();
        return write_json(
            stream,
            (200, "ok"),
            json!({"logged_out":true}),
            &["orbit_session=; Max-Age=0; HttpOnly; SameSite=Strict; Path=/api/".into()],
        );
    }
    let result = if post {
        match serde_json::from_slice::<Value>(&request.body) {
            Ok(body) if body.is_object() => dashboard.action(&request.path, &body, stop),
            _ => Err("Expected a JSON object"),
        }
    } else if request.path == "/api/state" {
        dashboard.snapshot()
    } else {
        return reject(stream, (404, "not found"));
    };
    match result {
        Ok(value) => write_json(stream, (200, "ok"), value, &[]),
        Err(reason) => write_json(stream, (409, "unavailable"), json!({"error":reason}), &[]),
    }
}

impl Dashboard {
    fn snapshot(&self) -> Result<Value, &'static str> {
        let runtime = self
            .runtime
            .inspect()
            .map_err(|_| "Runtime busy. Refresh to retry.")?;
        let mut snapshot = runtime_snapshot_json(&runtime);
        if let Some(providers) = &self.providers {
            for item in snapshot["providers"].as_array_mut().into_iter().flatten() {
                if item["adapter_available"] == true {
                    let status = providers.configured(item["id"].as_str().unwrap_or_default());
                    item["key_saved"] = json!(status.ok());
                }
            }
        }
        Ok(snapshot)
    }

    fn action(&self, path: &str, body: &Value, stop: &AtomicBool) -> Result<Value, &'static str> {
        if path == "/api/preference" {
            let snapshot = self.runtime.inspect().map_err(|_| "Runtime busy")?;
            let session_id = AgentSessionId(
                body["session"]
                    .as_u64()
                    .ok_or("Select an Agent session first")?,
            );
            if snapshot.selected_session != Some(session_id) {
                return Err("Active session changed. Refresh to retry.");
            }
            let model = match body.get("model") {
                Some(Value::Null) => None,
                Some(Value::String(model)) => Some(
                    snapshot
                        .models
                        .iter()
                        .find(|record| {
                            body["provider"] == record.key.provider.as_str()
                                && record.key.model.as_str() == model
                                && selectable(record)
                        })
                        .ok_or("Model unavailable under current policy")?
                        .key
                        .clone(),
                ),
                _ => return Err("Missing model selection"),
            };
            self.runtime
                .execute(RuntimeCommand::PreferModel { session_id, model })
                .map_err(|_| "Preference was not saved")?;
            return Ok(json!({"saved":true}));
        }
        let manager = self
            .providers
            .as_ref()
            .ok_or("Key management unavailable for this profile")?;
        let name = body["provider"]
            .as_str()
            .filter(|name| matches!(*name, "groq" | "openrouter"))
            .ok_or("Unsupported provider")?;
        match path {
            "/api/provider/save" | "/api/provider/update" => {
                manager.save(
                    name,
                    body["key"].as_str().ok_or("Missing key")?,
                    path.ends_with("update"),
                )?;
                Ok(json!({"saved":true}))
            }
            "/api/provider/remove" if body["confirm_remove"] == true => {
                manager.remove(name)?;
                Ok(json!({"removed":true}))
            }
            "/api/provider/discover" if body["allow_model_list"] == true => {
                let manager = Arc::clone(manager);
                let name = name.to_owned();
                let (tx, rx) = std::sync::mpsc::sync_channel(1);
                thread::Builder::new()
                    .name("orbit-model-list".into())
                    .spawn(move || {
                        let _ = tx.send(manager.discover(&name));
                    })
                    .map_err(|_| "Cannot start model discovery")?;
                while !stop.load(Ordering::Acquire) {
                    match rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(value) => return value,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(_) => break,
                    }
                }
                Err("Discovery interrupted")
            }
            _ => Err("Unknown action or missing confirmation"),
        }
    }
}

fn selectable(record: &ModelRecord) -> bool {
    LocalFirstPolicy::zero_cost_lock_enabled()
        && record
            .capabilities
            .contains(&orbit_models::Capability::Chat)
        && crate::providers::validate_registration(
            record.key.provider,
            std::slice::from_ref(record),
        )
        .is_ok()
}

fn read_request(
    stream: &mut TcpStream,
    stop: &AtomicBool,
) -> Result<HttpRequest, (u16, &'static str)> {
    let deadline = Instant::now() + Duration::from_secs(3);
    stream
        .set_read_timeout(Some(Duration::from_millis(150)))
        .map_err(|_| (408, "timeout"))?;
    let read = |stream: &mut TcpStream, buf: &mut [u8]| loop {
        if stop.load(Ordering::Acquire) || Instant::now() >= deadline {
            return Err((408, "request timeout"));
        }
        match stream.read(buf) {
            Ok(0) => return Err((400, "truncated request")),
            Ok(n) => return Ok(n),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                continue;
            }
            Err(_) => return Err((400, "read error")),
        }
    };
    let mut bytes = Vec::with_capacity(4096);
    let mut buffer = [0_u8; 4096];
    let header_end = loop {
        let count = read(stream, &mut buffer)?;
        let start = bytes.len().saturating_sub(3);
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_REQUEST_BYTES {
            return Err((413, "request too large"));
        }
        if let Some(index) = bytes[start..]
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
        {
            break start + index + 4;
        }
    };
    let head = std::str::from_utf8(&bytes[..header_end]).map_err(|_| (400, "invalid headers"))?;
    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or((400, "invalid request line"))?;
    let mut parts = request_line.split(' ');
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    if parts.next() != Some("HTTP/1.1")
        || parts.next().is_some()
        || method.len() > 16
        || !path.starts_with('/')
        || path.len() > 2048
        || path.contains('?')
    {
        return Err((400, "invalid request line"));
    }
    let mut headers = BTreeMap::new();
    for line in lines.take_while(|s| !s.is_empty()) {
        let (name, value) = line.split_once(':').ok_or((400, "invalid header"))?;
        if name.is_empty()
            || name.len() > 64
            || value.len() > 4096
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || value.contains(['\r', '\n', '\0'])
            || headers
                .insert(name.to_ascii_lowercase(), value.trim().to_owned())
                .is_some()
        {
            return Err((400, "invalid header"));
        }
    }
    if headers.contains_key("transfer-encoding") || headers.contains_key("content-encoding") {
        return Err((400, "unsupported encoding"));
    }
    let length = match headers.get("content-length") {
        Some(value) if value.bytes().all(|b| b.is_ascii_digit()) => value
            .parse::<usize>()
            .map_err(|_| (400, "invalid length"))?,
        None if method != "POST" => 0,
        _ => return Err((400, "invalid length")),
    };
    if length > MAX_BODY_BYTES || header_end + length > MAX_REQUEST_BYTES {
        return Err((413, "body too large"));
    }
    if bytes.len() > header_end + length || (method != "POST" && length != 0) {
        return Err((400, "unexpected body"));
    }
    let mut body = bytes[header_end..].to_vec();
    while body.len() < length {
        let limit = buffer.len().min(length - body.len());
        let count = read(stream, &mut buffer[..limit])?;
        body.extend_from_slice(&buffer[..count]);
    }
    Ok(HttpRequest {
        method: method.to_owned(),
        path: path.to_owned(),
        headers,
        body,
    })
}

fn write_json(
    stream: &mut TcpStream,
    status: (u16, &'static str),
    value: Value,
    extra_headers: &[String],
) -> std::io::Result<()> {
    let body = value.to_string();
    write_response(
        stream,
        status,
        "application/json; charset=utf-8",
        &body,
        extra_headers,
    )
}

fn write_response(
    stream: &mut TcpStream,
    status: (u16, &'static str),
    content_type: &str,
    body: &str,
    extra_headers: &[String],
) -> std::io::Result<()> {
    let mut response = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\nX-Frame-Options: DENY\r\nCross-Origin-Resource-Policy: same-origin\r\n",
        status.0,
        status.1,
        body.len()
    );
    for header in extra_headers {
        response.push_str(&format!("Set-Cookie: {header}\r\n"));
    }
    response.push_str("\r\n");
    response.push_str(body);
    stream.write_all(response.as_bytes())
}

pub fn runtime_snapshot_json(read_model: &RuntimeReadModel) -> Value {
    let providers = ProviderId::ALL
        .into_iter()
        .map(|provider| {
            let models: Vec<_> = read_model
                .models
                .iter()
                .filter(|record| record.key.provider == provider)
                .collect();
            let state = if models
                .iter()
                .any(|record| record.metadata_provenance == "offline-fixture")
            {
                "offline-fixture"
            } else if models.is_empty() {
                "unavailable"
            } else {
                "configured-unverified"
            };
            json!({
                "id": provider.as_str(),
                "state": state,
                "key_saved": null,
                "adapter_available": matches!(provider, ProviderId::Groq | ProviderId::OpenRouter),
                "model_count": models.len(),
                "live_inference_verified": false,
            })
        })
        .collect::<Vec<_>>();
    let models = read_model.models.iter().map(|record| {
        json!({
            "provider": record.key.provider.as_str(),
            "id": record.key.model.as_str(),
            "fixture": record.metadata_provenance=="offline-fixture",
            "availability": format!("{:?}", record.availability),
            "access": format!("{:?}", record.access),
            "terms": format!("{:?}", record.provider_terms),
            "cost": format!("{:?}", record.cost),
            "zero_cost_eligible": selectable(record),
            "context_limit": record.context_limit,
            "output_limit": record.output_limit,
            "capabilities": record.capabilities.iter().map(|capability| format!("{capability:?}")).collect::<Vec<_>>(),
            "metadata_freshness": format!("{:?}", record.metadata_freshness),
            "cost_freshness": format!("{:?}",record.cost_freshness),
            "ranking": {"available": false, "reason": "No verified benchmark evidence is connected to the Control Center"},
        })
    }).collect::<Vec<_>>();
    let sessions = read_model.sessions.iter().map(|session| {
        json!({
            "id": session.id.0,
            "mode": format!("{:?}", session.mode),
            "turn_count": session.turn_count,
            "context_file_count": session.files.len(),
            "preferred_model": session.preferred_model.as_ref().map(ToString::to_string),
            "active_task": session.active_task.map(|task| task.0),
            "latest_request": session.latest_request.as_ref().map(|(request, lifecycle)| json!({"id":request.0,"lifecycle":format!("{lifecycle:?}")})),
        })
    }).collect::<Vec<_>>();
    json!({
        "schema_version": 2,
        "product": "Orbit Control Center",
        "providers": providers,
        "models": models,
        "sessions": sessions,
        "selected_session": read_model.selected_session.map(|session| session.0),
        "routing": read_model.last_routing.as_ref().map(|routing| json!({
            "selected": routing.selected.as_ref().map(ToString::to_string),
            "state": format!("{:?}", routing.state),
            "exclusions": routing.exclusions.len(),
        })),
        "observatory": {
            "tokens": read_model.usage.as_ref().and_then(|u|u.total_tokens),
            "requests":read_model.usage.as_ref().map(|u|u.retained_request_count),
            "quotas":read_model.observatory.iter().flat_map(|o|&o.quota_observations).map(|q|json!({
                "provider":match &q.scope {orbit_models::QuotaScope::Provider(p)=>Some(p.as_str()),orbit_models::QuotaScope::Model(m)=>Some(m.provider.as_str()),_=>None},
                "remaining_requests":q.remaining_requests,"remaining_tokens":q.remaining_tokens,"freshness":format!("{:?}",q.freshness),"state":format!("{:?}",q.state)
            })).collect::<Vec<_>>(),
            "request_lifecycle": read_model.request_lifecycle.map(|lifecycle| format!("{lifecycle:?}")),
            "journal_entries": read_model.journal_entries,
            "checkpoint_entries": read_model.checkpoint_entries,
            "changes": read_model.changes.len(),
        },
        "skills_mcp": {
            "skills": read_model.skills.len(),
            "active":read_model.skills.iter().filter(|s|s.active).count(),
            "ready": read_model.mcp_servers.iter().filter(|s|s.state==crate::McpServerState::Ready).count(),
            "mcp_servers": read_model.mcp_servers.len(),
        },
        "security": {
            "bind": "127.0.0.1",
            "zero_cost_lock": LocalFirstPolicy::zero_cost_lock_enabled(),
            "hosted_ai_enabled": LocalFirstPolicy::hosted_ai_enabled(),
            "live_inference_verified": false,
            "credentials_exposed": false,
            "automatic_paid_fallback": false,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AgentMode, AgentRuntimeWorker, AgentSessionDriver, RuntimeWorkerConfig};
    use orbit_models::{
        AccessState, Availability, Capability, CostClassification, EvidenceFreshness, ModelKey,
        ProviderTerms,
    };

    fn fixture() -> (AgentRuntimeWorker, Dashboard) {
        let mut driver = AgentSessionDriver::new_default().unwrap();
        let mut record =
            ModelRecord::unverified(ModelKey::new(ProviderId::Groq, "offline-fixture").unwrap());
        record.capabilities.insert(Capability::Chat);
        record.context_limit = Some(8192);
        record.output_limit = Some(1024);
        record.access = AccessState::Authorized;
        record.provider_terms = ProviderTerms::Allowed;
        record.availability = Availability::Available;
        record.cost = CostClassification::VerifiedFree;
        record.cost_freshness = EvidenceFreshness::Fresh;
        record.metadata_freshness = EvidenceFreshness::Fresh;
        record.metadata_provenance = "offline-fixture".into();
        driver.register_model(record).unwrap();
        let worker = AgentRuntimeWorker::start(driver, RuntimeWorkerConfig::default()).unwrap();
        worker.client().create_session(AgentMode::Agent).unwrap();
        let dashboard = Dashboard {
            runtime: worker.gpui_client(),
            providers: Some(Arc::new(ProviderManager::fixture())),
        };
        (worker, dashboard)
    }

    #[test]
    fn login_code_is_one_time_session_material_not_a_url_value() {
        let mut state = SessionState::new().unwrap();
        let code = state.login_code.clone();
        assert_eq!(code.len(), 6);
        assert!(state.create_session(&code).is_some());
        assert!(state.create_session(&code).is_none());
        assert!(state.create_session("").is_none());
        let mut expired = SessionState::new().unwrap();
        expired.expires = Instant::now();
        assert!(
            expired
                .create_session(&expired.login_code.clone())
                .is_none()
        );
        let mut locked = SessionState::new().unwrap();
        for _ in 0..5 {
            assert!(locked.create_session("wrong").is_none());
        }
        assert!(locked.create_session(&locked.login_code.clone()).is_none());
        assert!(include_str!("control_center.html").contains("one-time code"));
    }

    #[test]
    fn control_center_requires_exact_loopback_host() {
        let (_worker, dashboard) = fixture();
        let (server, launch) = ControlCenterServer::serve(dashboard).unwrap();
        let address = &launch.url[7..launch.url.len() - 1];
        for (header, status) in [
            ("Host: localhost:3210".to_owned(), 400),
            ("Host: 192.168.1.10:3210".to_owned(), 400),
            (format!("Host: {address}"), 403),
            (
                format!("Host: {address}\r\nOrigin: http://127.0.0.1:0"),
                403,
            ),
            (format!("Host: {address}\r\nHost: {address}"), 400),
            (
                format!("Host: {address}\r\nTransfer-Encoding: chunked"),
                400,
            ),
            (format!("Host: {address}\r\nContent-Length: 0"), 400),
        ] {
            let mut stream = TcpStream::connect(address).unwrap();
            write!(
                stream,
                "POST /api/session HTTP/1.1\r\n{header}\r\nContent-Length: 0\r\n\r\n"
            )
            .unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            assert!(response.starts_with(&format!("HTTP/1.1 {status}")));
        }
        let mut stream = TcpStream::connect(address).unwrap();
        write!(
            stream,
            "POST /api/session HTTP/1.1\r\nHost: {address}\r\nContent-Length: 16385\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 413"));
        drop(server);
        assert!(TcpStream::connect(address).is_err());
    }

    #[test]
    fn loopback_server_requires_login_and_csrf_for_mutations() {
        let (worker, dashboard) = fixture();
        let (server, launch) = ControlCenterServer::serve(dashboard).unwrap();
        let address = &launch.url[7..launch.url.len() - 1];
        assert_eq!(launch.url, format!("http://{address}/"));
        let response = request(address, "GET", "/", None, None, "");
        assert!(response.contains("Orbit Control Center"));
        assert!(response.contains("frame-ancestors 'none'"));
        assert!(!response.contains("unsafe-inline"));
        assert!(request(address, "GET", "/api/state", None, None, "").starts_with("HTTP/1.1 401"));
        let data = json!({"code":launch.login_code}).to_string();
        let response = request(address, "POST", "/api/session", None, None, &data);
        assert!(response.starts_with("HTTP/1.1 200"));
        assert!(response.contains("HttpOnly; SameSite=Strict"));
        assert!(
            request(address, "POST", "/api/session", None, None, &data).starts_with("HTTP/1.1 401")
        );
        let cookie = response
            .lines()
            .find_map(|s| s.strip_prefix("Set-Cookie: "))
            .unwrap()
            .split(';')
            .next()
            .unwrap();
        let csrf =
            serde_json::from_str::<Value>(response.split_once("\r\n\r\n").unwrap().1).unwrap();
        let header = csrf["csrf"].as_str();
        assert!(
            request(address, "GET", "/api/state", Some(cookie), None, "")
                .starts_with("HTTP/1.1 401")
        );
        assert!(
            request(address, "GET", "/api/state", Some(cookie), header, "")
                .starts_with("HTTP/1.1 200")
        );
        let preferred=json!({"session":worker.client().inspect().unwrap().selected_session.unwrap().0,"provider":"groq","model":"offline-fixture"}).to_string();
        for bad in [None, Some("wrong")] {
            assert!(
                request(
                    address,
                    "POST",
                    "/api/preference",
                    Some(cookie),
                    bad,
                    &preferred
                )
                .starts_with("HTTP/1.1 401")
            );
        }
        assert!(
            request(
                address,
                "POST",
                "/api/preference",
                Some(cookie),
                header,
                &preferred
            )
            .starts_with("HTTP/1.1 200")
        );
        assert!(
            request(
                address,
                "POST",
                "/api/preference",
                Some(cookie),
                header,
                &preferred
            )
            .starts_with("HTTP/1.1 401")
        );
        assert_eq!(
            worker.client().inspect().unwrap().sessions[0]
                .preferred_model
                .as_ref()
                .unwrap()
                .model
                .as_str(),
            "offline-fixture"
        );
        drop(server);
    }

    #[test]
    fn expired_session_cannot_access_snapshot() {
        let mut state = SessionState::new().unwrap();
        let (token, csrf) = state.create_session(&state.login_code.clone()).unwrap();
        let request = HttpRequest {
            method: "GET".into(),
            path: "/api/state".into(),
            headers: BTreeMap::from([
                ("cookie".into(), format!("orbit_session={token}")),
                ("x-orbit-csrf".into(), csrf.to_owned()),
            ]),
            body: Vec::new(),
        };
        assert!(state.authorized(&request));
        state.expires = Instant::now();
        assert!(!state.authorized(&request));
    }

    #[test]
    fn provider_actions_do_not_authorize_dispatch_or_export_keys() {
        let (worker, dashboard) = fixture();
        let stop = AtomicBool::new(false);
        let body = json!({"provider":"groq","key":"gsk_synthetic_probe_only_01234567890123456789"});
        let save = dashboard
            .action("/api/provider/save", &body, &stop)
            .unwrap();
        let state = dashboard.snapshot().unwrap();
        assert!(!format!("{state}{save}").contains("synthetic_probe"));
        assert!(
            dashboard
                .action("/api/provider/discover", &body, &stop)
                .is_err()
        );
        assert!(
            dashboard
                .action("/api/provider/remove", &body, &stop)
                .is_err()
        );
        assert_eq!(state["models"].as_array().unwrap().len(), 1);
        assert!(state["observatory"]["request_lifecycle"].is_null());
        let old = state["selected_session"].clone();
        worker.client().create_session(AgentMode::Ask).unwrap();
        assert!(
            dashboard
                .action(
                    "/api/preference",
                    &json!({"session":old,"model":null}),
                    &stop
                )
                .is_err()
        );
    }

    #[test]
    fn browser_fixture() {
        let (_worker, dashboard) = fixture();
        let (_server, launch) = ControlCenterServer::serve(dashboard).unwrap();
        assert!(launch.url.starts_with("http://127.0.0.1:"));
        if std::env::var("ORBIT_CONTROL_CENTER_BROWSER_TEST").as_deref() == Ok("1") {
            let mut child = std::process::Command::new("node")
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/control_center.cjs"
                ))
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let mut stdin = child.stdin.take().unwrap();
            write!(
                stdin,
                "{}",
                json!({"url":launch.url,"code":launch.login_code})
            )
            .unwrap();
            drop(stdin);
            assert!(child.wait().unwrap().success());
        }
    }

    fn request(
        address: &str,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        csrf: Option<&str>,
        body: &str,
    ) -> String {
        let mut stream = TcpStream::connect(address).unwrap();
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        );
        if let Some(cookie) = cookie {
            request.push_str(&format!("Cookie: {cookie}\r\n"));
        }
        if let Some(csrf) = csrf {
            request.push_str(&format!("X-Orbit-CSRF: {csrf}\r\nX-Orbit-Sequence: 1\r\n"));
        }
        request.push_str("Origin: http://");
        request.push_str(address);
        request.push_str("\r\nConnection: close\r\n\r\n");
        request.push_str(body);
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }
}
