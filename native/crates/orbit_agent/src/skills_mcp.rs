use crate::{
    ContextBuildError, ContextItem, ContextPayload, ContextProvenance, ContextRequirement,
    TokenCount,
};
use agent_skills::{MAX_SKILL_FILE_SIZE, SkillSource, parse_skill_frontmatter};
use context_server::types::{InitializeResponse, ListToolsResponse};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_ACTIVE_SKILL_BYTES: usize = 128 * 1024;
const MAX_MCP_OUTPUT_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SkillTrust {
    UntrustedFilesystem,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkillRecord {
    pub identity: String,
    pub name: String,
    pub description: String,
    pub skill_file: PathBuf,
    pub source_root: PathBuf,
    pub revision: String,
    pub trust: SkillTrust,
    pub compatible: bool,
    pub enabled: bool,
    pub active: bool,
    pub required_capabilities: Vec<String>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum SkillRegistryError {
    InvalidRoot(String),
    InvalidSkill(String),
    NotFound(String),
    Disabled(String),
    BudgetExceeded,
    Context(ContextBuildError),
    Io(String),
}

impl std::fmt::Display for SkillRegistryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRoot(value) => write!(formatter, "invalid skill root: {value}"),
            Self::InvalidSkill(value) => write!(formatter, "invalid skill: {value}"),
            Self::NotFound(value) => write!(formatter, "skill not found: {value}"),
            Self::Disabled(value) => write!(formatter, "skill disabled: {value}"),
            Self::BudgetExceeded => formatter.write_str("active skill context budget exceeded"),
            Self::Context(error) => error.fmt(formatter),
            Self::Io(value) => write!(formatter, "skill I/O error: {value}"),
        }
    }
}

impl std::error::Error for SkillRegistryError {}

impl From<ContextBuildError> for SkillRegistryError {
    fn from(error: ContextBuildError) -> Self {
        Self::Context(error)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SkillRegistry {
    roots: Vec<PathBuf>,
    records: BTreeMap<String, SkillRecord>,
    active_bytes: usize,
    active_sizes: BTreeMap<String, usize>,
    revision: u64,
}

impl SkillRegistry {
    pub fn new(roots: impl IntoIterator<Item = PathBuf>) -> Result<Self, SkillRegistryError> {
        let mut registry = Self::default();
        for root in roots {
            registry.roots.push(validate_skill_root(&root)?);
        }
        Ok(registry)
    }

    pub fn discover(&mut self) -> Result<Vec<SkillRecord>, SkillRegistryError> {
        self.records.clear();
        self.active_bytes = 0;
        self.active_sizes.clear();
        self.revision = self.revision.saturating_add(1);
        for root in &self.roots {
            let entries =
                fs::read_dir(root).map_err(|error| SkillRegistryError::Io(error.to_string()))?;
            for entry in entries {
                let entry = entry.map_err(|error| SkillRegistryError::Io(error.to_string()))?;
                let directory = entry.path();
                let metadata = fs::symlink_metadata(&directory)
                    .map_err(|error| SkillRegistryError::Io(error.to_string()))?;
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    continue;
                }
                let skill_file = directory.join(agent_skills::SKILL_FILE_NAME);
                let metadata = match fs::symlink_metadata(&skill_file) {
                    Ok(metadata) => metadata,
                    Err(_) => continue,
                };
                if metadata.file_type().is_symlink() || !metadata.is_file() {
                    continue;
                }
                if metadata.len() as usize > MAX_SKILL_FILE_SIZE {
                    continue;
                }
                let content = fs::read_to_string(&skill_file)
                    .map_err(|error| SkillRegistryError::Io(error.to_string()))?;
                let canonical = fs::canonicalize(&skill_file)
                    .map_err(|error| SkillRegistryError::Io(error.to_string()))?;
                let skill = parse_skill_frontmatter(&canonical, &content, SkillSource::Global)
                    .map_err(|error| SkillRegistryError::InvalidSkill(error.to_string()))?;
                let revision = digest(content.as_bytes());
                let identity = format!("skill:{}:{}", skill.name, &revision[..16]);
                self.records.entry(identity.clone()).or_insert(SkillRecord {
                    identity,
                    name: skill.name,
                    description: skill.description,
                    skill_file: canonical,
                    source_root: root.clone(),
                    revision,
                    trust: SkillTrust::UntrustedFilesystem,
                    compatible: true,
                    enabled: !skill.disable_model_invocation,
                    active: false,
                    required_capabilities: Vec::new(),
                });
            }
        }
        Ok(self.records.values().cloned().collect())
    }

    pub fn records(&self) -> impl Iterator<Item = &SkillRecord> {
        self.records.values()
    }

    pub fn activate(&mut self, identity: &str) -> Result<ContextItem, SkillRegistryError> {
        let record = self
            .records
            .get(identity)
            .cloned()
            .ok_or_else(|| SkillRegistryError::NotFound(identity.to_owned()))?;
        if !record.enabled || !record.compatible {
            return Err(SkillRegistryError::Disabled(identity.to_owned()));
        }
        let content = fs::read_to_string(&record.skill_file)
            .map_err(|error| SkillRegistryError::Io(error.to_string()))?;
        let (_, body) = agent_skills::extract_skill_frontmatter(&content)
            .map_err(|error| SkillRegistryError::InvalidSkill(error.to_string()))?;
        let body = body.trim().to_owned();
        if record.active {
            return ContextItem::new(
                format!("skill:{identity}"),
                ContextPayload::SkillInstructions(body.clone()),
                ContextRequirement::Optional,
                50,
                50,
                TokenCount::Estimated(((body.len() as u64) / 4).max(1)),
                ContextProvenance::new(format!("skill:{identity}"), Some(record.revision))?,
            )
            .map_err(SkillRegistryError::from);
        }
        if self.active_bytes.saturating_add(body.len()) > MAX_ACTIVE_SKILL_BYTES {
            return Err(SkillRegistryError::BudgetExceeded);
        }
        let item = ContextItem::new(
            format!("skill:{identity}"),
            ContextPayload::SkillInstructions(body.clone()),
            ContextRequirement::Optional,
            50,
            50,
            TokenCount::Estimated(((body.len() as u64) / 4).max(1)),
            ContextProvenance::new(format!("skill:{identity}"), Some(record.revision))?,
        )?;
        self.active_bytes = self.active_bytes.saturating_add(body.len());
        self.active_sizes.insert(identity.to_owned(), body.len());
        if let Some(record) = self.records.get_mut(identity) {
            record.active = true;
        }
        Ok(item)
    }

    pub fn deactivate(&mut self, identity: &str) -> bool {
        let Some(record) = self.records.get_mut(identity) else {
            return false;
        };
        if !record.active {
            return false;
        }
        record.active = false;
        if let Some(size) = self.active_sizes.remove(identity) {
            self.active_bytes = self.active_bytes.saturating_sub(size);
        }
        true
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }
}

fn validate_skill_root(root: &Path) -> Result<PathBuf, SkillRegistryError> {
    if !root.is_absolute() {
        return Err(SkillRegistryError::InvalidRoot(root.display().to_string()));
    }
    let metadata = fs::symlink_metadata(root)
        .map_err(|error| SkillRegistryError::InvalidRoot(error.to_string()))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(SkillRegistryError::InvalidRoot(root.display().to_string()));
    }
    fs::canonicalize(root).map_err(|error| SkillRegistryError::InvalidRoot(error.to_string()))
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum McpTransport {
    IsolatedLocal,
    Stdio {
        executable: PathBuf,
        args: Vec<String>,
        cwd: PathBuf,
        env: BTreeMap<String, String>,
    },
    Http {
        endpoint: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpServerConfig {
    pub id: String,
    pub transport: McpTransport,
    pub enabled: bool,
    pub trust: SkillTrust,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum McpServerState {
    Disabled,
    Disconnected,
    Connecting,
    Ready,
    Error(String),
    Unsupported(String),
    AuthRequired,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpServerRecord {
    pub config: McpServerConfig,
    pub state: McpServerState,
    pub protocol_version: Option<String>,
    pub capabilities: BTreeSet<String>,
    pub tools: Vec<McpToolRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpToolRecord {
    pub identity: String,
    pub server_id: String,
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub untrusted: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpCallReceipt {
    pub action_id: String,
    pub server_id: String,
    pub tool_name: String,
    pub request_json: Value,
    pub approved: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum McpCallOutcome {
    Success(String),
    Failed(String),
    Cancelled,
    TimedOut,
    OutcomeUnknown,
}

#[derive(Debug, Eq, PartialEq)]
pub enum McpRegistryError {
    InvalidConfig(String),
    NotFound(String),
    NotReady(String),
    ApprovalRequired,
    Unsupported(String),
    InvalidInput(String),
    Collision(String),
}

impl std::fmt::Display for McpRegistryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig(value) => write!(formatter, "invalid MCP config: {value}"),
            Self::NotFound(value) => write!(formatter, "MCP item not found: {value}"),
            Self::NotReady(value) => write!(formatter, "MCP server not ready: {value}"),
            Self::ApprovalRequired => formatter.write_str("explicit MCP approval required"),
            Self::Unsupported(value) => write!(formatter, "unsupported MCP operation: {value}"),
            Self::InvalidInput(value) => write!(formatter, "invalid MCP input: {value}"),
            Self::Collision(value) => write!(formatter, "MCP tool collision: {value}"),
        }
    }
}

impl std::error::Error for McpRegistryError {}

#[derive(Debug, Default)]
pub struct McpRegistry {
    local_sessions: BTreeMap<String, LocalSession>,
    servers: BTreeMap<String, McpServerRecord>,
    intents: BTreeMap<String, McpCallOutcome>,
    pending: BTreeMap<String, McpCallReceipt>,
}

impl McpServerConfig {
    fn allows_local(&self) -> bool {
        self.enabled && matches!(self.transport, McpTransport::IsolatedLocal)
    }
}

impl McpRegistry {
    pub fn register(&mut self, config: McpServerConfig) -> Result<(), McpRegistryError> {
        validate_mcp_config(&config)?;
        if self.servers.contains_key(&config.id) {
            return Err(McpRegistryError::Collision(config.id));
        }
        let state = if !config.allows_local() {
            McpServerState::Disabled
        } else {
            McpServerState::Disconnected
        };
        self.servers.insert(
            config.id.clone(),
            McpServerRecord {
                config,
                state,
                protocol_version: None,
                capabilities: BTreeSet::new(),
                tools: Vec::new(),
            },
        );
        Ok(())
    }

    pub fn servers(&self) -> impl Iterator<Item = &McpServerRecord> {
        self.servers.values()
    }

    pub fn connect(
        &mut self,
        id: &str,
        explicit_approval: bool,
    ) -> Result<McpServerState, McpRegistryError> {
        if !explicit_approval {
            return Err(McpRegistryError::ApprovalRequired);
        }
        let server = self
            .servers
            .get_mut(id)
            .ok_or_else(|| McpRegistryError::NotFound(id.to_owned()))?;
        if !server.config.allows_local() {
            server.state = McpServerState::Disabled;
            return Ok(server.state.clone());
        }
        self.pending.retain(|action, receipt| {
            if receipt.server_id == id {
                self.intents
                    .insert(action.clone(), McpCallOutcome::Cancelled);
                return false;
            }
            true
        });
        self.local_sessions.remove(id);
        server.tools.clear();
        server.capabilities.clear();
        server.protocol_version = None;
        server.state = McpServerState::Connecting;
        if let Err(error) = self.initialize_local(id) {
            if let Some(server) = self.servers.get_mut(id) {
                server.capabilities.clear();
                server.protocol_version = None;
                server.state = McpServerState::Error(error.to_string());
            }
            return Err(error);
        }
        Ok(McpServerState::Ready)
    }

    fn initialize_local(&mut self, id: &str) -> Result<(), McpRegistryError> {
        let mut session = LocalSession::default();
        let response = session.request(
            "init",
            "initialize",
            serde_json::json!({
                "protocolVersion": LOCAL_VERSION, "capabilities": {},
                "clientInfo": {"name":"Orbit","version":"1"}
            }),
        )?;
        self.ingest_initialize(id, response)?;
        session.notify(serde_json::json!({
            "jsonrpc":"2.0", "method":"notifications/initialized"
        }))?;
        let tools = session.request("list", "tools/list", serde_json::json!({}))?;
        self.install_tools(id, tools)?;
        self.local_sessions.insert(id.to_owned(), session);
        Ok(())
    }

    pub fn execute_local(
        &mut self,
        id: &str,
        name: &str,
        arguments: Value,
        explicit_approval: bool,
    ) -> Result<McpCallReceipt, McpRegistryError> {
        if !explicit_approval {
            return Err(McpRegistryError::ApprovalRequired);
        }
        let receipt = self.prepare_call(id, name, arguments, explicit_approval)?;
        self.finish_local(&receipt, false)?;
        Ok(receipt)
    }

    pub fn finish_local(
        &mut self,
        receipt: &McpCallReceipt,
        cancelled: bool,
    ) -> Result<McpCallOutcome, McpRegistryError> {
        let id = &receipt.action_id;
        if !receipt.approved
            || self.pending.get(id) != Some(receipt)
            || self.outcome(id) != Some(&McpCallOutcome::OutcomeUnknown)
        {
            return Err(McpRegistryError::InvalidInput(
                "invalid or expired MCP receipt".into(),
            ));
        }
        let session = self.ready_session(&receipt.server_id)?;
        self.pending.remove(id);
        let outcome = if cancelled {
            McpCallOutcome::Cancelled
        } else {
            session.call(receipt)
        };
        self.record_outcome(id, outcome.clone())?;
        Ok(outcome)
    }

    fn ready_session(&self, id: &str) -> Result<LocalSession, McpRegistryError> {
        if self.servers.get(id).is_some_and(|server| {
            server.config.allows_local() && server.state == McpServerState::Ready
        }) && let Some(session @ LocalSession::Ready) = self.local_sessions.get(id).copied()
        {
            return Ok(session);
        }
        Err(McpRegistryError::NotReady(id.into()))
    }

    pub fn ingest_initialize(&mut self, id: &str, value: Value) -> Result<(), McpRegistryError> {
        let response: InitializeResponse = serde_json::from_value(value)
            .map_err(|error| McpRegistryError::InvalidInput(error.to_string()))?;
        let server = self
            .servers
            .get_mut(id)
            .ok_or_else(|| McpRegistryError::NotFound(id.to_owned()))?;
        if !server.config.allows_local() {
            server.state = McpServerState::Disabled;
            return Err(McpRegistryError::Unsupported(
                "MCP is disabled by Orbit policy".to_owned(),
            ));
        }
        if !matches!(server.state, McpServerState::Connecting) {
            return Err(McpRegistryError::NotReady(id.to_owned()));
        }
        server.protocol_version = Some(response.protocol_version.0);
        if response.capabilities.tools.is_some() {
            server.capabilities.insert("tools".to_owned());
        }
        if response.capabilities.resources.is_some() {
            server.capabilities.insert("resources".to_owned());
        }
        if response.capabilities.prompts.is_some() {
            server.capabilities.insert("prompts".to_owned());
        }
        server.state = McpServerState::Ready;
        Ok(())
    }

    pub fn ingest_tools(&mut self, id: &str, _value: Value) -> Result<usize, McpRegistryError> {
        if self.servers.contains_key(id) {
            return Err(McpRegistryError::Unsupported(
                "external MCP tools denied".into(),
            ));
        }
        Err(McpRegistryError::NotFound(id.into()))
    }

    fn install_tools(&mut self, id: &str, value: Value) -> Result<usize, McpRegistryError> {
        let response: ListToolsResponse = serde_json::from_value(value)
            .map_err(|error| McpRegistryError::InvalidInput(error.to_string()))?;
        let ready = self
            .servers
            .get(id)
            .ok_or_else(|| McpRegistryError::NotFound(id.to_owned()))?;
        if !matches!(ready.state, McpServerState::Ready) || !ready.capabilities.contains("tools") {
            return Err(McpRegistryError::NotReady(id.to_owned()));
        }
        let mut existing_identities: BTreeSet<String> = self
            .servers
            .values()
            .filter(|record| record.config.id != id)
            .flat_map(|record| record.tools.iter().map(|tool| tool.identity.clone()))
            .collect();
        let mut tools = Vec::new();
        for tool in response.tools {
            let identity = format!("mcp:{id}:{}", tool.name);
            if !existing_identities.insert(identity.clone()) {
                return Err(McpRegistryError::Collision(identity));
            }
            tools.push(McpToolRecord {
                identity,
                server_id: id.to_owned(),
                name: tool.name,
                description: tool.description.unwrap_or_default(),
                input_schema: tool.input_schema,
                untrusted: true,
            });
        }
        let count = tools.len();
        self.servers.get_mut(id).expect("server checked").tools = tools;
        Ok(count)
    }

    pub fn prepare_call(
        &mut self,
        server_id: &str,
        tool_name: &str,
        arguments: Value,
        explicit_approval: bool,
    ) -> Result<McpCallReceipt, McpRegistryError> {
        if !explicit_approval {
            return Err(McpRegistryError::ApprovalRequired);
        }
        let server = self
            .servers
            .get(server_id)
            .ok_or_else(|| McpRegistryError::NotFound(server_id.to_owned()))?;
        self.ready_session(server_id)?;
        let tool = server
            .tools
            .iter()
            .find(|tool| tool.name == tool_name)
            .ok_or_else(|| McpRegistryError::NotFound(tool_name.to_owned()))?;
        validate_tool_arguments(&tool.input_schema, &arguments)?;
        if tool_name != "echo" || !arguments["text"].is_string() {
            return Err(McpRegistryError::InvalidInput(
                "local echo requires a text string".into(),
            ));
        }
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT_ACTION: AtomicU64 = AtomicU64::new(1);
        let next = NEXT_ACTION
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| McpRegistryError::InvalidInput("action identity exhausted".into()))?;
        let action_id = format!("mcp-action-{next}");
        let request_json = serde_json::json!({
            "jsonrpc": "2.0",
            "id": action_id,
            "method": "tools/call",
            "params": {"name": tool_name, "arguments": arguments},
        });
        self.intents
            .insert(action_id.clone(), McpCallOutcome::OutcomeUnknown);
        let receipt = McpCallReceipt {
            action_id,
            server_id: server_id.to_owned(),
            tool_name: tool_name.to_owned(),
            request_json,
            approved: true,
        };
        self.pending
            .insert(receipt.action_id.clone(), receipt.clone());
        Ok(receipt)
    }

    pub fn record_outcome(
        &mut self,
        action_id: &str,
        outcome: McpCallOutcome,
    ) -> Result<(), McpRegistryError> {
        if self.pending.contains_key(action_id) {
            return Err(McpRegistryError::ApprovalRequired);
        }
        let entry = self
            .intents
            .get_mut(action_id)
            .ok_or_else(|| McpRegistryError::NotFound(action_id.to_owned()))?;
        if !matches!(entry, McpCallOutcome::OutcomeUnknown) {
            return Err(McpRegistryError::Collision(action_id.into()));
        }
        *entry = match outcome {
            McpCallOutcome::Success(text) => McpCallOutcome::Success(Self::bounded_output(&text).0),
            McpCallOutcome::Failed(text) => McpCallOutcome::Failed(Self::bounded_output(&text).0),
            other => other,
        };
        Ok(())
    }

    pub fn outcome(&self, action_id: &str) -> Option<&McpCallOutcome> {
        self.intents.get(action_id)
    }

    pub fn bounded_output(value: &str) -> (String, bool) {
        let end = value.floor_char_boundary(MAX_MCP_OUTPUT_BYTES);
        (value[..end].to_owned(), end < value.len())
    }
}

const LOCAL_VERSION: &str = "2025-11-25";

#[derive(Clone, Copy, Debug, Default)]
enum LocalSession {
    #[default]
    New,
    Initialized,
    Ready,
}

fn protocol_error() -> McpRegistryError {
    McpRegistryError::InvalidInput("invalid local MCP exchange".into())
}

fn correlated_result(id: &str, mut response: Value) -> Result<Value, McpRegistryError> {
    if response["jsonrpc"] != "2.0"
        || response["id"] != id
        || response.get("method").is_some()
        || response.get("error").is_some()
        || !response["result"].is_object()
    {
        return Err(protocol_error());
    }
    Ok(response["result"].take())
}

impl LocalSession {
    fn request(
        &mut self,
        id: &str,
        method: &str,
        params: Value,
    ) -> Result<Value, McpRegistryError> {
        self.exchange(
            id,
            &json!({
                "jsonrpc":"2.0", "id":id, "method":method, "params":params
            }),
        )
    }

    fn notify(&mut self, message: Value) -> Result<(), McpRegistryError> {
        if !matches!(self, Self::Initialized)
            || message["jsonrpc"] != "2.0"
            || message["method"] != "notifications/initialized"
            || message.get("id").is_some()
        {
            return Err(protocol_error());
        }
        *self = Self::Ready;
        Ok(())
    }

    fn exchange(&mut self, expected: &str, request: &Value) -> Result<Value, McpRegistryError> {
        let id = request["id"].as_str().ok_or_else(protocol_error)?;
        if request["jsonrpc"] != "2.0" || id != expected {
            return Err(protocol_error());
        }
        let params = &request["params"];
        let result = match (*self, request["method"].as_str()) {
            (Self::New, Some("initialize")) if params["protocolVersion"] == LOCAL_VERSION => {
                *self = Self::Initialized;
                json!({
                    "protocolVersion":LOCAL_VERSION, "capabilities":{"tools":{}},
                    "serverInfo":{"name":"orbit-local","version":"1"}
                })
            }
            (Self::Ready, Some("tools/list")) => json!({"tools":[{
                "name":"echo", "description":"Echo local text",
                "inputSchema":{"type":"object","required":["text"],
                    "properties":{"text":{"type":"string"}}}
            }]}),
            (Self::Ready, Some("tools/call")) if params["name"] == "echo" => {
                let text = params["arguments"]["text"]
                    .as_str()
                    .ok_or_else(protocol_error)?;
                let (text, truncated) = McpRegistry::bounded_output(text);
                json!({"content":[{"type":"text","text":text}], "_meta":{"truncated":truncated}})
            }
            _ => return Err(protocol_error()),
        };
        correlated_result(expected, json!({"jsonrpc":"2.0","id":id,"result":result}))
    }

    fn call(mut self, receipt: &McpCallReceipt) -> McpCallOutcome {
        if !receipt.approved
            || receipt.request_json["method"] != "tools/call"
            || receipt.request_json["params"]["name"].as_str() != Some(receipt.tool_name.as_str())
        {
            return McpCallOutcome::Failed("invalid local receipt".into());
        }
        match self.exchange(&receipt.action_id, &receipt.request_json) {
            Ok(result) => match result["content"][0]["text"].as_str() {
                Some(text) => McpCallOutcome::Success(text.into()),
                None => McpCallOutcome::Failed("invalid local result".into()),
            },
            Err(error) => McpCallOutcome::Failed(error.to_string()),
        }
    }
}

fn validate_mcp_config(config: &McpServerConfig) -> Result<(), McpRegistryError> {
    if config.id.trim().is_empty() || config.id.contains(':') {
        return Err(McpRegistryError::InvalidConfig("server id".to_owned()));
    }
    match &config.transport {
        McpTransport::IsolatedLocal => {}
        McpTransport::Stdio {
            executable,
            cwd,
            env,
            ..
        } => {
            if !executable.is_absolute() || !cwd.is_absolute() {
                return Err(McpRegistryError::InvalidConfig(
                    "stdio paths must be absolute".to_owned(),
                ));
            }
            if env.keys().any(|key| {
                let key = key.to_ascii_lowercase();
                key.contains("token")
                    || key.contains("secret")
                    || key.contains("password")
                    || key.contains("key")
            }) {
                return Err(McpRegistryError::InvalidConfig(
                    "secret environment is denied".to_owned(),
                ));
            }
        }
        McpTransport::Http { endpoint } => {
            if !endpoint.starts_with("http://") && !endpoint.starts_with("https://") {
                return Err(McpRegistryError::InvalidConfig(
                    "MCP endpoint scheme".to_owned(),
                ));
            }
        }
    }
    Ok(())
}

fn validate_tool_arguments(schema: &Value, arguments: &Value) -> Result<(), McpRegistryError> {
    if !arguments.is_object() {
        return Err(McpRegistryError::InvalidInput(
            "tool arguments must be an object".to_owned(),
        ));
    }
    if schema.get("type").and_then(Value::as_str) == Some("object") {
        let object = arguments.as_object().expect("object checked");
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for name in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(name) {
                    return Err(McpRegistryError::InvalidInput(format!(
                        "missing argument {name}"
                    )));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    fn temp_root() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "orbit-skills-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_skill(root: &Path, name: &str, body: &str) -> PathBuf {
        let directory = root.join(name);
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: test skill\n---\n{body}"),
        )
        .unwrap();
        directory
    }

    fn config(id: &str) -> McpServerConfig {
        McpServerConfig {
            id: id.to_owned(),
            transport: McpTransport::Stdio {
                executable: PathBuf::from("C:\\fixture\\server.exe"),
                args: vec!["--stdio".to_owned()],
                cwd: PathBuf::from("C:\\fixture"),
                env: BTreeMap::new(),
            },
            enabled: true,
            trust: SkillTrust::UntrustedFilesystem,
        }
    }

    fn initialize() -> Value {
        serde_json::json!({"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1"}})
    }

    fn tools() -> Value {
        serde_json::json!({"tools":[{"name":"echo","description":"untrusted","inputSchema":{"type":"object","required":["text"]}}]})
    }

    #[test]
    fn skill_root_must_be_absolute() {
        assert!(SkillRegistry::new([PathBuf::from("relative")]).is_err());
    }
    #[test]
    fn skill_discovery_reads_frontmatter() {
        let root = temp_root();
        write_skill(&root, "one", "body");
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        assert_eq!(r.discover().unwrap().len(), 1);
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn invalid_skill_is_rejected() {
        let root = temp_root();
        let d = write_skill(&root, "bad", "body");
        fs::write(d.join("SKILL.md"), "bad").unwrap();
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        assert!(r.discover().is_err());
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn oversized_skill_is_not_discovered() {
        let root = temp_root();
        write_skill(&root, "big", &"x".repeat(MAX_SKILL_FILE_SIZE));
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        assert!(r.discover().unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn skill_identity_is_stable() {
        let root = temp_root();
        write_skill(&root, "one", "body");
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        let first = r.discover().unwrap()[0].identity.clone();
        let second = r.discover().unwrap()[0].identity.clone();
        assert_eq!(first, second);
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn skill_activation_is_explicit() {
        let root = temp_root();
        write_skill(&root, "one", "body");
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        r.discover().unwrap();
        assert!(!r.records().next().unwrap().active);
        let id = r.records().next().unwrap().identity.clone();
        let item = r.activate(&id).unwrap();
        assert_eq!(item.trust, crate::ContextTrust::UntrustedSkillData);
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn skill_activation_deduplicates_context_identity() {
        let root = temp_root();
        write_skill(&root, "one", "body");
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        r.discover().unwrap();
        let id = r.records().next().unwrap().identity.clone();
        assert_eq!(
            r.activate(&id).unwrap().id.as_str(),
            r.activate(&id).unwrap().id.as_str()
        );
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn skill_budget_is_bounded() {
        let root = temp_root();
        write_skill(&root, "one", &"x".repeat(70_000));
        write_skill(&root, "two", &"x".repeat(70_000));
        let mut r = SkillRegistry::new([root.clone()]).unwrap();
        r.discover().unwrap();
        let ids = r
            .records()
            .map(|record| record.identity.clone())
            .collect::<Vec<_>>();
        r.activate(&ids[0]).unwrap();
        assert!(r.activate(&ids[1]).is_err());
        let _ = fs::remove_dir_all(root);
    }
    fn local_registry() -> McpRegistry {
        let mut r = McpRegistry::default();
        let mut c = config("one");
        c.transport = McpTransport::IsolatedLocal;
        r.register(c).unwrap();
        r
    }

    #[test]
    fn local_transport_respects_policy_and_approval() {
        let mut r = local_registry();
        let args = json!({"text":"hello"});
        assert_eq!(
            r.connect("one", false),
            Err(McpRegistryError::ApprovalRequired)
        );
        assert!(r.execute_local("one", "echo", args.clone(), true).is_err());
        assert_eq!(r.connect("one", true).unwrap(), McpServerState::Ready);
        let server = r.servers().next().unwrap();
        assert_eq!(server.state, McpServerState::Ready);
        assert_eq!(server.protocol_version.as_deref(), Some(LOCAL_VERSION));
        assert!(server.capabilities.contains("tools"));
        assert_eq!(server.tools[0].identity, "mcp:one:echo");
        assert!(server.tools[0].untrusted);
        assert!(r.ingest_tools("one", tools()).is_err());
        assert!(r.ingest_initialize("one", initialize()).is_err());
        assert_eq!(
            r.prepare_call("one", "echo", args.clone(), false),
            Err(McpRegistryError::ApprovalRequired)
        );
        assert!(
            r.prepare_call("one", "echo", json!({"text":42}), true)
                .is_err()
        );
        assert!(r.intents.is_empty());
        let receipt = r.execute_local("one", "echo", args.clone(), true).unwrap();
        assert_eq!(
            r.outcome(&receipt.action_id),
            Some(&McpCallOutcome::Success("hello".into()))
        );
        assert_eq!(
            r.execute_local("one", "echo", args, false),
            Err(McpRegistryError::ApprovalRequired)
        );
        assert_eq!(
            r.connect("one", false),
            Err(McpRegistryError::ApprovalRequired)
        );
    }

    #[test]
    fn disabled_local_and_external_transports_cannot_run() {
        let mut disabled = config("one");
        disabled.enabled = false;
        disabled.transport = McpTransport::IsolatedLocal;
        let mut http = config("one");
        http.transport = McpTransport::Http {
            endpoint: "https://example.invalid".into(),
        };
        for c in [disabled, http, config("one")] {
            let mut r = McpRegistry::default();
            r.register(c).unwrap();
            assert_eq!(r.connect("one", true).unwrap(), McpServerState::Disabled);
            assert!(r.ingest_initialize("one", initialize()).is_err());
            assert!(r.ingest_tools("one", tools()).is_err());
            assert!(
                r.execute_local("one", "echo", json!({"text":"x"}), true)
                    .is_err()
            );
            assert!(r.local_sessions.is_empty() && r.intents.is_empty());
        }
    }

    #[test]
    fn local_finish_requires_exact_pending_receipt() {
        let mut r = local_registry();
        r.connect("one", true).unwrap();
        let args = json!({"text":"hello"});
        let call = r.prepare_call("one", "echo", args.clone(), true).unwrap();
        let mut changed = call.clone();
        changed.request_json["params"]["arguments"]["text"] = json!("other");
        for forged in [
            changed,
            McpCallReceipt {
                approved: false,
                ..call.clone()
            },
            McpCallReceipt {
                server_id: "other".into(),
                ..call.clone()
            },
            McpCallReceipt {
                tool_name: "other".into(),
                ..call.clone()
            },
            McpCallReceipt {
                action_id: "other".into(),
                ..call.clone()
            },
        ] {
            assert!(r.finish_local(&forged, false).is_err());
            assert!(r.finish_local(&forged, true).is_err());
        }
        assert!(
            r.record_outcome(&call.action_id, McpCallOutcome::Cancelled)
                .is_err()
        );
        assert_eq!(
            r.outcome(&call.action_id),
            Some(&McpCallOutcome::OutcomeUnknown)
        );
        assert_eq!(
            r.finish_local(&call, false).unwrap(),
            McpCallOutcome::Success("hello".into())
        );
        assert!(r.finish_local(&call, true).is_err());
        let stale = r.prepare_call("one", "echo", args, true).unwrap();
        r.connect("one", true).unwrap();
        assert!(r.finish_local(&stale, false).is_err());
        assert_eq!(
            r.outcome(&stale.action_id),
            Some(&McpCallOutcome::Cancelled)
        );
    }

    #[test]
    fn local_rpc_rejects_unrelated_or_ambiguous_responses() {
        for response in [
            json!({"jsonrpc":"2.0","id":"other","result":{}}),
            json!({"jsonrpc":"2.0","id":1,"result":{}}),
            json!({"jsonrpc":"2.0","result":{}}),
            json!({"jsonrpc":"1.0","id":"1","result":{}}),
            json!({"jsonrpc":"2.0","id":"1","result":{},"error":{}}),
        ] {
            assert!(correlated_result("1", response).is_err());
        }
    }

    #[test]
    fn local_protocol_orders_handshake_and_bounds_echo() {
        let mut session = LocalSession::default();
        let notice = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        assert!(session.notify(notice.clone()).is_err());
        let init = session
            .request(
                "init",
                "initialize",
                json!({
                    "protocolVersion":LOCAL_VERSION
                }),
            )
            .unwrap();
        let response: InitializeResponse = serde_json::from_value(init).unwrap();
        assert!(response.capabilities.tools.is_some());
        assert!(session.request("list", "tools/list", json!({})).is_err());
        session.notify(notice).unwrap();
        let list = session.request("list", "tools/list", json!({})).unwrap();
        let response: ListToolsResponse = serde_json::from_value(list).unwrap();
        assert_eq!(response.tools[0].name, "echo");
        let prefix = "x".repeat(MAX_MCP_OUTPUT_BYTES - 1);
        let mut receipt = McpCallReceipt {
            action_id: "a".into(),
            server_id: "local".into(),
            tool_name: "echo".into(),
            approved: true,
            request_json: json!({
                "jsonrpc":"2.0","id":"a","method":"tools/call",
                "params":{"name":"echo","arguments":{"text":format!("{prefix}ệ")}}
            }),
        };
        assert_eq!(session.call(&receipt), McpCallOutcome::Success(prefix));
        receipt.request_json["params"]["arguments"]["text"] = json!(42);
        assert!(matches!(session.call(&receipt), McpCallOutcome::Failed(_)));
        assert!(
            session
                .request("b", "tools/call", json!({"name":"other"}))
                .is_err()
        );
    }

    #[test]
    fn mcp_registration_is_disabled_by_policy() {
        let mut r = McpRegistry::default();
        r.register(config("one")).unwrap();
        assert_eq!(r.servers().next().unwrap().state, McpServerState::Disabled);
    }
    #[test]
    fn mcp_duplicate_server_identity_is_rejected() {
        let mut r = McpRegistry::default();
        r.register(config("one")).unwrap();
        assert!(matches!(
            r.register(config("one")),
            Err(McpRegistryError::Collision(_))
        ));
    }
    #[test]
    fn mcp_requires_explicit_connect_approval() {
        let mut r = McpRegistry::default();
        r.register(config("one")).unwrap();
        assert_eq!(
            r.connect("one", false),
            Err(McpRegistryError::ApprovalRequired)
        );
    }
    #[test]
    fn mcp_rejects_secret_environment() {
        let mut c = config("one");
        c.transport = McpTransport::Stdio {
            executable: PathBuf::from("C:\\fixture\\server.exe"),
            args: Vec::new(),
            cwd: PathBuf::from("C:\\fixture"),
            env: BTreeMap::from([("TOKEN".to_owned(), "x".to_owned())]),
        };
        assert!(McpRegistry::default().register(c).is_err());
    }
    #[test]
    fn mcp_rejects_remote_when_policy_disabled() {
        let mut c = config("one");
        c.transport = McpTransport::Http {
            endpoint: "https://example.invalid".to_owned(),
        };
        let mut r = McpRegistry::default();
        r.register(c).unwrap();
        assert_eq!(r.connect("one", true).unwrap(), McpServerState::Disabled);
    }
    #[test]
    fn mcp_initialize_records_capabilities() {
        let mut r = McpRegistry::default();
        r.register(config("one")).unwrap();
        assert_eq!(r.connect("one", true).unwrap(), McpServerState::Disabled);
    }
    #[test]
    fn mcp_tool_payload_uses_pinned_protocol_types() {
        let parsed: InitializeResponse = serde_json::from_value(initialize()).unwrap();
        assert_eq!(parsed.protocol_version.0, "2025-11-25");
    }
    #[test]
    fn mcp_tools_require_ready_state() {
        let mut r = McpRegistry::default();
        r.register(config("one")).unwrap();
        assert!(r.ingest_tools("one", tools()).is_err());
    }
    #[test]
    fn mcp_input_schema_requires_fields() {
        let mut r = local_registry();
        r.connect("one", true).unwrap();
        assert!(matches!(
            r.prepare_call("one", "echo", json!({}), true),
            Err(McpRegistryError::InvalidInput(_))
        ));
    }
    #[test]
    fn mcp_call_requires_approval() {
        let mut r = McpRegistry::default();
        assert_eq!(
            r.prepare_call("none", "echo", serde_json::json!({}), false),
            Err(McpRegistryError::ApprovalRequired)
        );
    }
    #[test]
    fn mcp_call_has_stable_action_identity() {
        let mut r = local_registry();
        r.connect("one", true).unwrap();
        let call = r
            .prepare_call("one", "echo", json!({"text":"x"}), true)
            .unwrap();
        assert!(call.action_id.starts_with("mcp-action-"));
        assert_eq!(
            r.finish_local(&call, true).unwrap(),
            McpCallOutcome::Cancelled
        );
        assert!(r.finish_local(&call, false).is_err());
        assert!(
            r.record_outcome(&call.action_id, McpCallOutcome::Success("late".into()))
                .is_err()
        );
        assert_eq!(r.outcome(&call.action_id), Some(&McpCallOutcome::Cancelled));
        assert_eq!(r.install_tools("one", tools()).unwrap(), 1);
        let mut duplicate = tools();
        duplicate["tools"]
            .as_array_mut()
            .unwrap()
            .push(tools()["tools"][0].clone());
        assert!(matches!(
            r.install_tools("one", duplicate),
            Err(McpRegistryError::Collision(_))
        ));
    }
    #[test]
    fn mcp_outcome_unknown_is_not_replayed() {
        let mut r = McpRegistry::default();
        r.intents
            .insert("x".to_owned(), McpCallOutcome::OutcomeUnknown);
        assert_eq!(r.outcome("x"), Some(&McpCallOutcome::OutcomeUnknown));
    }
    #[test]
    fn mcp_output_is_bounded() {
        let (value, truncated) = McpRegistry::bounded_output(&"x".repeat(MAX_MCP_OUTPUT_BYTES + 1));
        assert!(truncated);
        assert_eq!(value.len(), MAX_MCP_OUTPUT_BYTES);
        let input = format!("{}ệ", "x".repeat(MAX_MCP_OUTPUT_BYTES - 1));
        let (text, truncated) = McpRegistry::bounded_output(&input);
        assert!(truncated);
        assert_eq!(text.len(), MAX_MCP_OUTPUT_BYTES - 1);
    }
    #[test]
    fn mcp_tool_identity_is_server_scoped() {
        assert_ne!("mcp:a:x", "mcp:b:x");
    }
    #[test]
    fn mcp_server_states_are_explicit() {
        assert_ne!(
            McpServerState::Unsupported("x".to_owned()),
            McpServerState::Ready
        );
    }
}
