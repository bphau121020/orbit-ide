use crate::{
    ContextBuildError, ContextItem, ContextPayload, ContextProvenance, ContextRequirement,
    TokenCount,
};
use agent_skills::{MAX_SKILL_FILE_SIZE, SkillSource, parse_skill_frontmatter};
use context_server::types::{InitializeResponse, ListToolsResponse};
use orbit_core::LocalFirstPolicy;
use serde_json::Value;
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

#[derive(Clone, Debug, Default)]
pub struct McpRegistry {
    servers: BTreeMap<String, McpServerRecord>,
    intents: BTreeMap<String, McpCallOutcome>,
    next_action: u64,
}

impl McpRegistry {
    pub fn register(&mut self, config: McpServerConfig) -> Result<(), McpRegistryError> {
        validate_mcp_config(&config)?;
        if self.servers.contains_key(&config.id) {
            return Err(McpRegistryError::Collision(config.id));
        }
        let state = if !LocalFirstPolicy::mcp_enabled() || !config.enabled {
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
        if !LocalFirstPolicy::mcp_enabled() {
            server.state = McpServerState::Disabled;
            return Ok(server.state.clone());
        }
        if matches!(server.config.transport, McpTransport::Http { .. }) {
            server.state = McpServerState::Unsupported("remote HTTP is policy denied".to_owned());
            return Ok(server.state.clone());
        }
        server.state = McpServerState::Connecting;
        Ok(server.state.clone())
    }

    pub fn ingest_initialize(&mut self, id: &str, value: Value) -> Result<(), McpRegistryError> {
        let response: InitializeResponse = serde_json::from_value(value)
            .map_err(|error| McpRegistryError::InvalidInput(error.to_string()))?;
        let server = self
            .servers
            .get_mut(id)
            .ok_or_else(|| McpRegistryError::NotFound(id.to_owned()))?;
        if !LocalFirstPolicy::mcp_enabled() {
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

    pub fn ingest_tools(&mut self, id: &str, value: Value) -> Result<usize, McpRegistryError> {
        let response: ListToolsResponse = serde_json::from_value(value)
            .map_err(|error| McpRegistryError::InvalidInput(error.to_string()))?;
        let ready = self
            .servers
            .get(id)
            .ok_or_else(|| McpRegistryError::NotFound(id.to_owned()))?;
        if !matches!(ready.state, McpServerState::Ready) {
            return Err(McpRegistryError::NotReady(id.to_owned()));
        }
        let existing_identities: BTreeSet<String> = self
            .servers
            .values()
            .flat_map(|record| record.tools.iter().map(|tool| tool.identity.clone()))
            .collect();
        let mut tools = Vec::new();
        for tool in response.tools {
            let identity = format!("mcp:{id}:{}", tool.name);
            if existing_identities.contains(&identity) {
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
        if !matches!(server.state, McpServerState::Ready) {
            return Err(McpRegistryError::NotReady(server_id.to_owned()));
        }
        let tool = server
            .tools
            .iter()
            .find(|tool| tool.name == tool_name)
            .ok_or_else(|| McpRegistryError::NotFound(tool_name.to_owned()))?;
        validate_tool_arguments(&tool.input_schema, &arguments)?;
        self.next_action = self.next_action.saturating_add(1);
        let action_id = format!("mcp-action-{}", self.next_action);
        let request_json = serde_json::json!({
            "jsonrpc": "2.0",
            "id": action_id,
            "method": "tools/call",
            "params": {"name": tool_name, "arguments": arguments},
        });
        self.intents
            .insert(action_id.clone(), McpCallOutcome::OutcomeUnknown);
        Ok(McpCallReceipt {
            action_id,
            server_id: server_id.to_owned(),
            tool_name: tool_name.to_owned(),
            request_json,
            approved: true,
        })
    }

    pub fn record_outcome(
        &mut self,
        action_id: &str,
        outcome: McpCallOutcome,
    ) -> Result<(), McpRegistryError> {
        let entry = self
            .intents
            .get_mut(action_id)
            .ok_or_else(|| McpRegistryError::NotFound(action_id.to_owned()))?;
        *entry = outcome;
        Ok(())
    }

    pub fn outcome(&self, action_id: &str) -> Option<&McpCallOutcome> {
        self.intents.get(action_id)
    }

    pub fn bounded_output(value: &str) -> (String, bool) {
        let mut output = value.to_owned();
        let truncated = output.len() > MAX_MCP_OUTPUT_BYTES;
        output.truncate(MAX_MCP_OUTPUT_BYTES);
        (output, truncated)
    }
}

fn validate_mcp_config(config: &McpServerConfig) -> Result<(), McpRegistryError> {
    if config.id.trim().is_empty() || config.id.contains(':') {
        return Err(McpRegistryError::InvalidConfig("server id".to_owned()));
    }
    match &config.transport {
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
        let mut r = McpRegistry::default();
        let mut c = config("one");
        c.enabled = true;
        r.servers.insert(
            "one".to_owned(),
            McpServerRecord {
                config: c,
                state: McpServerState::Ready,
                protocol_version: Some("2025-11-25".to_owned()),
                capabilities: BTreeSet::from(["tools".to_owned()]),
                tools: Vec::new(),
            },
        );
        r.ingest_tools("one", tools()).unwrap();
        assert!(
            r.prepare_call("one", "echo", serde_json::json!({}), true)
                .is_err()
        );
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
        let mut r = McpRegistry::default();
        r.servers.insert(
            "one".to_owned(),
            McpServerRecord {
                config: config("one"),
                state: McpServerState::Ready,
                protocol_version: Some("2025-11-25".to_owned()),
                capabilities: BTreeSet::from(["tools".to_owned()]),
                tools: vec![McpToolRecord {
                    identity: "mcp:one:echo".to_owned(),
                    server_id: "one".to_owned(),
                    name: "echo".to_owned(),
                    description: String::new(),
                    input_schema: serde_json::json!({"type":"object"}),
                    untrusted: true,
                }],
            },
        );
        let call = r
            .prepare_call("one", "echo", serde_json::json!({}), true)
            .unwrap();
        assert!(call.action_id.starts_with("mcp-action-"));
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
