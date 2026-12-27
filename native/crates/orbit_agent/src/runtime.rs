use crate::checkpoint::{
    ActionId, CheckpointId, CheckpointLedger, CheckpointMetadata, ContextBudgetMetadata,
    FileReference, ModelRequestRef, ProgressSummary, RecoverySafetyState,
};
use crate::context::{
    ContextAssembler, ContextBuildError, ContextItem, ContextItemId, ContextPayload,
    ContextProvenance, ContextRequirement, ContextSession, TokenCount,
};
use crate::domain::{DomainCoordinator, DomainError};
use crate::gateway::{
    AiGateway, DispatchAuthorizer, DispatchContext, DispatchReceipt, EventAcceptance, GatewayError,
    ProviderAdapter, ProviderRequest, ProviderSignal, StreamEvent, StreamEventKind,
};
use crate::journal::{
    JournalError, JournalStatus, ToolActionRecord, ToolEffect, ToolExecutionJournal,
};
use crate::recovery::RecoveryBudget;
use crate::review::{
    ChangeKind, ChangeOrigin, ChangeRecord, ReviewDisposition, ReviewError, ReviewLedger,
};
use crate::skills_mcp::{
    McpRegistry, McpRegistryError, McpServerConfig, McpServerState, SkillRegistry,
    SkillRegistryError,
};
use crate::tool_permissions::{
    ApprovalId, PermissionDecision, PermissionError, PermissionReason, ToolKind, ToolPermission,
    ToolPermissionEngine, ToolRequest,
};
use crate::tools::{
    NativeBufferCoordinator, ToolError, ToolOperation, ToolOutcome, ToolRegistry, ToolResult,
    WorkspaceBoundary,
};
use orbit_models::{
    ModelKey, ModelRecord, ObservatoryModel, ObservatorySnapshot, ProviderId, RequestId,
    RequestLifecycle, RoutingDecision, RoutingRequest, UsageCompleteness, UsageSummary,
};
use orbit_store::{
    ChangeRecord as StoreChangeRecord, JournalRecord, NetworkAttemptRecord, OrbitStore,
    RequestLifecycleRecord, RequestRecord, SessionRecord, StoreError, TaskRecord, TurnRecord,
    UsageEventRecord,
};
use orbit_tasks::{
    FailureReason, ProjectId, QueueReadModel, TaskError, TaskId, TaskSnapshot, TaskSpec, TaskState,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AgentSessionId(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AgentTurnId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentMode {
    Ask,
    Agent,
    Plan,
    Queue,
}

impl AgentMode {
    const fn allows_task_start(self) -> bool {
        matches!(self, Self::Agent | Self::Queue)
    }

    const fn allows_tool(self, kind: ToolKind) -> bool {
        match self {
            Self::Ask => matches!(kind, ToolKind::Read | ToolKind::Search),
            Self::Agent | Self::Queue => true,
            Self::Plan => false,
        }
    }
}

fn mode_label(mode: AgentMode) -> &'static str {
    match mode {
        AgentMode::Ask => "Ask",
        AgentMode::Agent => "Agent",
        AgentMode::Plan => "Plan",
        AgentMode::Queue => "Queue",
    }
}

fn parse_mode(value: &str) -> Option<AgentMode> {
    match value {
        "Ask" => Some(AgentMode::Ask),
        "Agent" => Some(AgentMode::Agent),
        "Plan" => Some(AgentMode::Plan),
        "Queue" => Some(AgentMode::Queue),
        _ => None,
    }
}

fn parse_request_lifecycle(value: &str) -> Option<RequestLifecycle> {
    match value {
        "Started" | "DispatchAuthorized" | "DispatchBoundaryEntered" => {
            Some(RequestLifecycle::Started)
        }
        "Streaming" => Some(RequestLifecycle::Streaming),
        "Completed" => Some(RequestLifecycle::Completed),
        "Failed" => Some(RequestLifecycle::Failed),
        "Cancelled" => Some(RequestLifecycle::Cancelled),
        "RateLimited" => Some(RequestLifecycle::RateLimited),
        "QuotaExhausted" => Some(RequestLifecycle::QuotaExhausted),
        _ => None,
    }
}

fn parse_model_key(provider: &str, model: &str) -> Option<ModelKey> {
    let provider = ProviderId::ALL
        .into_iter()
        .find(|candidate| candidate.as_str() == provider)?;
    ModelKey::new(provider, model).ok()
}

fn parse_change_kind(value: &str) -> Option<ChangeKind> {
    match value {
        "Added" => Some(ChangeKind::Added),
        "Modified" => Some(ChangeKind::Modified),
        "Deleted" => Some(ChangeKind::Deleted),
        "Renamed" => Some(ChangeKind::Renamed),
        _ => None,
    }
}

fn parse_change_origin(value: &str) -> Option<ChangeOrigin> {
    match value {
        "Agent" => Some(ChangeOrigin::Agent),
        "User" => Some(ChangeOrigin::User),
        "External" => Some(ChangeOrigin::External),
        "Unknown" => Some(ChangeOrigin::Unknown),
        _ => None,
    }
}

fn parse_review_disposition(value: &str) -> Option<ReviewDisposition> {
    match value {
        "Pending" => Some(ReviewDisposition::Pending),
        "Accepted" => Some(ReviewDisposition::Accepted),
        "Rejected" => Some(ReviewDisposition::Rejected),
        "Conflict" => Some(ReviewDisposition::Conflict),
        _ => None,
    }
}

fn checkpoint_recovery_label(state: &RecoverySafetyState) -> &'static str {
    match state {
        RecoverySafetyState::Prepared => "Prepared",
        RecoverySafetyState::ReadyToResume => "ReadyToResume",
        RecoverySafetyState::RequiresReconciliation => "RequiresReconciliation",
        RecoverySafetyState::Invalid => "Invalid",
    }
}

fn checkpoint_payload(checkpoint: &CheckpointMetadata) -> String {
    json!({
        "format_version": 1,
        "checkpoint_id": checkpoint.checkpoint_id.as_str(),
        "task_id": checkpoint.task_id.0,
        "attempt_task_id": checkpoint.attempt_id.task_id.0,
        "attempt_sequence": checkpoint.attempt_id.sequence,
        "session_ref": checkpoint.session_ref.as_str(),
        "model_request_ref": checkpoint.model_request_ref.as_ref().map(ModelRequestRef::as_str),
        "sequence": checkpoint.sequence,
        "created_at_unix_seconds": checkpoint.created_at_unix_seconds,
        "completed_actions": checkpoint.completed_actions.iter().map(|action| action.as_str()).collect::<Vec<_>>(),
        "pending_actions": checkpoint.pending_actions.iter().map(|action| action.as_str()).collect::<Vec<_>>(),
        "task_objective": checkpoint.task_objective,
        "progress": {
            "completed_steps": checkpoint.progress.completed_steps,
            "remaining_work": checkpoint.progress.remaining_work,
            "unresolved_issues": checkpoint.progress.unresolved_issues,
        },
        "relevant_files": checkpoint.relevant_files.iter().map(|file| json!({"path": file.path, "symbol": file.symbol})).collect::<Vec<_>>(),
        "context_budget": {
            "input_tokens": checkpoint.context_budget.input_tokens,
            "output_tokens": checkpoint.context_budget.output_tokens,
            "context_window": checkpoint.context_budget.context_window,
            "remaining_tokens": checkpoint.context_budget.remaining_tokens,
        },
        "recovery_safety": checkpoint_recovery_label(&checkpoint.recovery_safety),
    })
    .to_string()
}

fn checkpoint_string<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("checkpoint field {key} is missing"))
}

fn checkpoint_u64(value: &Value, key: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("checkpoint field {key} is invalid"))
}

fn checkpoint_strings(value: &Value, key: &str) -> Result<Vec<String>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("checkpoint field {key} is invalid"))?
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|value| !value.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("checkpoint field {key} contains an invalid reference"))
        })
        .collect()
}

fn parse_checkpoint_payload(
    payload_json: &str,
    record: &orbit_store::CheckpointRecord,
) -> Result<CheckpointMetadata, String> {
    let value: Value = serde_json::from_str(payload_json)
        .map_err(|error| format!("checkpoint payload JSON is invalid: {error}"))?;
    if value.get("format_version").and_then(Value::as_u64) != Some(1) {
        return Err("unsupported checkpoint payload version".to_owned());
    }
    let checkpoint_id = CheckpointId::new(checkpoint_string(&value, "checkpoint_id")?)
        .map_err(|error| error.to_string())?;
    let task_id = TaskId(checkpoint_u64(&value, "task_id")?);
    let attempt_task_id = TaskId(checkpoint_u64(&value, "attempt_task_id")?);
    let attempt_id = orbit_tasks::ExecutionAttemptId {
        task_id: attempt_task_id,
        sequence: checkpoint_u64(&value, "attempt_sequence")?,
    };
    let session_ref = crate::SessionRef::new(checkpoint_string(&value, "session_ref")?)
        .map_err(|error| error.to_string())?;
    let model_request_ref = value
        .get("model_request_ref")
        .and_then(Value::as_str)
        .map(|value| ModelRequestRef::new(value).map_err(|error| error.to_string()))
        .transpose()?;
    let completed_actions = checkpoint_strings(&value, "completed_actions")?
        .into_iter()
        .map(|value| ActionId::new(value).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let pending_actions = checkpoint_strings(&value, "pending_actions")?
        .into_iter()
        .map(|value| ActionId::new(value).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let progress = value
        .get("progress")
        .ok_or_else(|| "checkpoint progress is missing".to_owned())?;
    let progress = ProgressSummary {
        completed_steps: checkpoint_strings(progress, "completed_steps")?,
        remaining_work: checkpoint_strings(progress, "remaining_work")?,
        unresolved_issues: checkpoint_strings(progress, "unresolved_issues")?,
    };
    let relevant_files = value
        .get("relevant_files")
        .and_then(Value::as_array)
        .ok_or_else(|| "checkpoint relevant_files is invalid".to_owned())?
        .iter()
        .map(|file| {
            let path = checkpoint_string(file, "path")?.to_owned();
            let symbol = file
                .get("symbol")
                .and_then(Value::as_str)
                .map(str::to_owned);
            FileReference::new(path, symbol).map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let budget = value
        .get("context_budget")
        .ok_or_else(|| "checkpoint context_budget is missing".to_owned())?;
    let context_budget = ContextBudgetMetadata {
        input_tokens: budget.get("input_tokens").and_then(Value::as_u64),
        output_tokens: budget.get("output_tokens").and_then(Value::as_u64),
        context_window: budget.get("context_window").and_then(Value::as_u64),
        remaining_tokens: budget.get("remaining_tokens").and_then(Value::as_u64),
    };
    let recovery_safety = match checkpoint_string(&value, "recovery_safety")? {
        "Prepared" => RecoverySafetyState::Prepared,
        "ReadyToResume" => RecoverySafetyState::ReadyToResume,
        "RequiresReconciliation" => RecoverySafetyState::RequiresReconciliation,
        _ => return Err("invalid checkpoint recovery safety".to_owned()),
    };
    let checkpoint = CheckpointMetadata {
        checkpoint_id,
        task_id,
        attempt_id,
        session_ref,
        model_request_ref,
        sequence: checkpoint_u64(&value, "sequence")?,
        created_at_unix_seconds: checkpoint_u64(&value, "created_at_unix_seconds")?,
        completed_actions,
        pending_actions,
        task_objective: checkpoint_string(&value, "task_objective")?.to_owned(),
        progress,
        relevant_files,
        context_budget,
        recovery_safety,
    };
    checkpoint.validate().map_err(|error| error.to_string())?;
    if checkpoint.task_id.0 != record.task_id
        || checkpoint.attempt_id.sequence != record.attempt_id
        || checkpoint.session_ref.as_str() != record.session_ref
    {
        return Err("checkpoint storage identity mismatch".to_owned());
    }
    Ok(checkpoint)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToolInvocation {
    Agent,
    ExplicitCommand,
    ReviewRollback,
}

pub enum RuntimeCommand {
    RegisterModel {
        record: ModelRecord,
    },
    RegisterProvider {
        provider: Box<dyn ProviderAdapter>,
    },
    GrantPermission {
        permission: ToolPermission,
    },
    ConfigureToolWorkspace {
        boundary: WorkspaceBoundary,
    },
    ConfigureNativeBufferCoordinator {
        coordinator: Arc<dyn NativeBufferCoordinator>,
    },
    ConfigureSkillRoots {
        roots: Vec<PathBuf>,
    },
    ActivateSkill {
        identity: String,
    },
    RegisterMcpServer {
        config: McpServerConfig,
    },
    ConnectMcpServer {
        id: String,
        explicit_approval: bool,
    },
    CallLocalMcp {
        id: String,
        text: String,
        explicit_approval: bool,
        cancelled: bool,
        now_ms: u64,
    },
    CreateSession {
        mode: AgentMode,
    },
    SelectSession {
        session_id: AgentSessionId,
    },
    SetMode {
        session_id: AgentSessionId,
        mode: AgentMode,
    },
    PreferModel {
        session_id: AgentSessionId,
        model: Option<ModelKey>,
    },
    SubmitPrompt {
        session_id: Option<AgentSessionId>,
        prompt: String,
        now_ms: u64,
    },
    AttachContext {
        session_id: AgentSessionId,
        item: ContextItem,
    },
    RemoveContext {
        session_id: AgentSessionId,
        item_id: ContextItemId,
    },
    EnqueueTask {
        session_id: AgentSessionId,
        project_id: ProjectId,
        title: String,
        instructions: String,
        now_ms: u64,
    },
    DispatchTurn {
        session_id: AgentSessionId,
        turn_id: AgentTurnId,
        model: ModelKey,
        now_ms: u64,
    },
    StartEligibleTask {
        context_window: u64,
        reserved_output: u64,
        safety_margin: u64,
        now_ms: u64,
    },
    PauseTask {
        now_ms: u64,
    },
    ResumeTask {
        now_ms: u64,
    },
    CancelSessionRequest {
        session_id: AgentSessionId,
        request_id: RequestId,
        now_ms: u64,
    },
    RequestCancellation {
        now_ms: u64,
    },
    ApproveAction {
        request: ToolRequest,
        approval_id: ApprovalId,
        expires_at_ms: u64,
        now_ms: u64,
    },
    DenyAction {
        request: ToolRequest,
        now_ms: u64,
    },
    ExecuteTool {
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        operation: ToolOperation,
        now_ms: u64,
    },
    ExecuteUserCommand {
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        operation: ToolOperation,
        now_ms: u64,
    },
    InspectChanges,
    UndoChange {
        change_id: u64,
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        now_ms: u64,
    },
    ReviewChange {
        change_id: u64,
        decision: ReviewDisposition,
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        now_ms: u64,
    },
    AcceptStreamEvent {
        event: StreamEvent,
    },
    Inspect,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeCommandResult {
    ModelPreferenceUpdated,
    ModelRegistered,
    ProviderRegistered,
    PermissionGranted,
    ToolRegistryConfigured,
    NativeBufferCoordinatorConfigured,
    SkillsConfigured {
        count: usize,
    },
    SkillActivated {
        session_id: AgentSessionId,
        item_id: ContextItemId,
    },
    McpServerRegistered,
    LocalMcpFinished {
        action_id: String,
        outcome: crate::skills_mcp::McpCallOutcome,
    },
    McpConnectionState {
        id: String,
        state: McpServerState,
    },
    Changes {
        changes: Vec<ChangeRecord>,
    },
    SessionCreated {
        session_id: AgentSessionId,
    },
    SessionSelected {
        session_id: AgentSessionId,
    },
    ModeChanged {
        session_id: AgentSessionId,
        mode: AgentMode,
    },
    PromptAccepted {
        session_id: AgentSessionId,
        turn_id: AgentTurnId,
        task_id: Option<TaskId>,
    },
    ContextUpdated {
        session_id: AgentSessionId,
    },
    TaskEnqueued {
        snapshot: TaskSnapshot,
    },
    TaskStarted {
        task_id: TaskId,
        attempt: orbit_tasks::ExecutionAttemptId,
        request: DispatchReceipt,
        routing: RoutingDecision,
    },
    TaskWaiting {
        task_id: TaskId,
        routing: RoutingDecision,
    },
    TaskStateChanged {
        snapshot: TaskSnapshot,
    },
    CancellationRequested {
        task_id: TaskId,
    },
    PermissionChecked {
        decision: PermissionDecision,
        reason: PermissionReason,
    },
    ToolExecuted {
        task_id: TaskId,
        action_id: ActionId,
        result: ToolResult,
    },
    ChangeReviewed {
        change: ChangeRecord,
        result: ToolResult,
    },
    StreamApplied {
        acceptance: EventAcceptance,
        lifecycle: Option<RequestLifecycle>,
    },
    Inspection {
        read_model: RuntimeReadModel,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeEvent {
    SessionUpdated {
        session_id: AgentSessionId,
        mode: AgentMode,
    },
    TurnUpdated {
        session_id: AgentSessionId,
        turn_id: AgentTurnId,
    },
    TaskUpdated {
        task_id: TaskId,
        state: TaskState,
    },
    RequestLifecycle {
        request_id: RequestId,
        lifecycle: RequestLifecycle,
    },
    StreamDelta {
        request_id: RequestId,
        bytes: usize,
    },
    StreamText {
        request_id: RequestId,
        text: String,
    },
    PermissionDecision {
        task_id: TaskId,
        decision: PermissionDecision,
        reason: PermissionReason,
    },
    ToolCompleted {
        task_id: TaskId,
        action_id: ActionId,
        outcome: ToolOutcome,
    },
    Error {
        message: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeReadModel {
    pub selected_session: Option<AgentSessionId>,
    pub sessions: Vec<AgentSessionReadModel>,
    pub models: Vec<ModelRecord>,
    pub last_routing: Option<RoutingDecision>,
    pub task_queue: QueueReadModel,
    pub observatory: Option<ObservatorySnapshot>,
    pub request_lifecycle: Option<RequestLifecycle>,
    pub usage: Option<UsageSummary>,
    pub permission_audits: Vec<crate::tool_permissions::PermissionAudit>,
    pub journal_entries: usize,
    pub checkpoint_entries: usize,
    pub changes: Vec<ChangeRecord>,
    pub skills: Vec<crate::skills_mcp::SkillRecord>,
    pub mcp_servers: Vec<crate::skills_mcp::McpServerRecord>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentSessionReadModel {
    pub latest_request: Option<(RequestId, RequestLifecycle)>,
    pub preferred_model: Option<ModelKey>,
    pub files: Vec<(ContextItemId, String)>,
    pub id: AgentSessionId,
    pub mode: AgentMode,
    pub turn_count: usize,
    pub active_task: Option<TaskId>,
    pub turns: Vec<AgentTurnReadModel>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentTurnReadModel {
    pub activity: Vec<String>,
    pub id: AgentTurnId,
    pub prompt: String,
    pub response: String,
}

#[derive(Debug)]
pub enum RuntimeError {
    SessionNotFound(AgentSessionId),
    TaskNotFound(TaskId),
    NoSelectedSession,
    InvalidPrompt,
    NoEligibleTask,
    NoEligibleModel(RoutingDecision),
    ModeDenied(AgentMode),
    Unsupported(&'static str),
    InvalidState(&'static str),
    Context(ContextBuildError),
    Domain(DomainError),
    Gateway(GatewayError),
    Permission(PermissionError),
    Task(TaskError),
    Journal(JournalError),
    Checkpoint(crate::checkpoint::CheckpointLedgerError),
    Store(StoreError),
    Tool(ToolError),
    Review(ReviewError),
    Skills(SkillRegistryError),
    Mcp(McpRegistryError),
    IdentityOverflow,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionNotFound(id) => write!(formatter, "session not found: {}", id.0),
            Self::TaskNotFound(id) => write!(formatter, "task not found: {}", id.0),
            Self::NoSelectedSession => formatter.write_str("no selected session"),
            Self::InvalidPrompt => formatter.write_str("prompt must not be empty"),
            Self::NoEligibleTask => formatter.write_str("no eligible task"),
            Self::NoEligibleModel(_) => formatter.write_str("no eligible model"),
            Self::ModeDenied(mode) => write!(formatter, "mode denied operation: {mode:?}"),
            Self::Unsupported(operation) => {
                write!(formatter, "unsupported runtime operation: {operation}")
            }
            Self::InvalidState(state) => write!(formatter, "invalid runtime state: {state}"),
            Self::Context(error) => error.fmt(formatter),
            Self::Domain(error) => write!(formatter, "domain error: {error:?}"),
            Self::Gateway(error) => write!(formatter, "gateway error: {error:?}"),
            Self::Permission(error) => error.fmt(formatter),
            Self::Task(error) => error.fmt(formatter),
            Self::Journal(error) => error.fmt(formatter),
            Self::Checkpoint(error) => write!(formatter, "checkpoint error: {error:?}"),
            Self::Store(error) => write!(formatter, "store error: {error}"),
            Self::Tool(error) => write!(formatter, "tool error: {error}"),
            Self::Review(error) => write!(formatter, "review error: {error}"),
            Self::Skills(error) => write!(formatter, "skills error: {error}"),
            Self::Mcp(error) => write!(formatter, "MCP error: {error}"),
            Self::IdentityOverflow => formatter.write_str("runtime identity overflow"),
        }
    }
}

impl std::error::Error for RuntimeError {}

impl From<ContextBuildError> for RuntimeError {
    fn from(error: ContextBuildError) -> Self {
        Self::Context(error)
    }
}

impl From<DomainError> for RuntimeError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl From<GatewayError> for RuntimeError {
    fn from(error: GatewayError) -> Self {
        Self::Gateway(error)
    }
}

impl From<PermissionError> for RuntimeError {
    fn from(error: PermissionError) -> Self {
        Self::Permission(error)
    }
}

impl From<TaskError> for RuntimeError {
    fn from(error: TaskError) -> Self {
        Self::Task(error)
    }
}

impl From<JournalError> for RuntimeError {
    fn from(error: JournalError) -> Self {
        Self::Journal(error)
    }
}

impl From<crate::checkpoint::CheckpointLedgerError> for RuntimeError {
    fn from(error: crate::checkpoint::CheckpointLedgerError) -> Self {
        Self::Checkpoint(error)
    }
}

impl From<StoreError> for RuntimeError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<ToolError> for RuntimeError {
    fn from(error: ToolError) -> Self {
        Self::Tool(error)
    }
}

impl From<ReviewError> for RuntimeError {
    fn from(error: ReviewError) -> Self {
        Self::Review(error)
    }
}

impl From<SkillRegistryError> for RuntimeError {
    fn from(error: SkillRegistryError) -> Self {
        Self::Skills(error)
    }
}

impl From<McpRegistryError> for RuntimeError {
    fn from(error: McpRegistryError) -> Self {
        Self::Mcp(error)
    }
}

type StoredFile = (
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    bool,
    u32,
    u32,
    bool,
    u64,
);

fn all_context_items(context: &ContextAssembler) -> Result<Vec<ContextItem>, RuntimeError> {
    let selection = context.select(&crate::ContextBudget::new(u64::MAX, 0, 0)?)?;
    if !selection.omitted_optional.is_empty() {
        return Err(RuntimeError::InvalidState("Context token overflow"));
    }
    Ok(selection.items)
}

fn edit_session_files(
    store: &OrbitStore,
    session: &mut RuntimeSession,
    edit: impl FnOnce(&mut ContextAssembler) -> Result<(), RuntimeError>,
) -> Result<(), RuntimeError> {
    let mut staged = ContextAssembler::new(128, 128 * 1024);
    for item in all_context_items(&session.context)? {
        staged.add(item)?;
    }
    edit(&mut staged)?;
    let files: Vec<StoredFile> = all_context_items(&staged)?
        .into_iter()
        .filter_map(|item| {
            let ContextPayload::FileReference(file) = item.payload else {
                return None;
            };
            Some((
                item.id.as_str().to_owned(),
                file.path,
                file.symbol,
                item.source.source,
                item.source.revision,
                item.requirement == ContextRequirement::Required,
                item.priority,
                item.relevance,
                matches!(item.tokens, TokenCount::Verified(_)),
                item.tokens.value(),
            ))
        })
        .collect();
    store.save_session_files(session.id.0, json!(files).to_string())?;
    session.context = staged;
    Ok(())
}

struct RuntimeSession {
    id: AgentSessionId,
    reference: crate::SessionRef,
    mode: AgentMode,
    preferred_model: Option<ModelKey>,
    turns: BTreeMap<AgentTurnId, String>,
    context: ContextAssembler,
    context_session: ContextSession,
    responses: BTreeMap<AgentTurnId, String>,
    active_task: Option<TaskId>,
}

pub struct AgentSessionDriver {
    gateway: AiGateway,
    permissions: ToolPermissionEngine,
    journal: ToolExecutionJournal,
    checkpoints: CheckpointLedger,
    sessions: BTreeMap<AgentSessionId, RuntimeSession>,
    selected_session: Option<AgentSessionId>,
    task_sessions: BTreeMap<TaskId, AgentSessionId>,
    task_turns: BTreeMap<TaskId, (AgentSessionId, AgentTurnId)>,
    activity: VecDeque<(AgentSessionId, AgentTurnId, String)>,
    request_tasks: BTreeMap<RequestId, TaskId>,
    request_turns: BTreeMap<RequestId, (AgentSessionId, AgentTurnId)>,
    request_models: BTreeMap<RequestId, ModelKey>,
    request_attempts: BTreeMap<RequestId, (u64, u64)>,
    request_lifecycle_sequences: BTreeMap<RequestId, u64>,
    request_lifecycles: BTreeMap<RequestId, RequestLifecycle>,
    last_routing: Option<RoutingDecision>,
    events: VecDeque<RuntimeEvent>,
    event_capacity: usize,
    next_session_id: u64,
    next_turn_id: u64,
    next_task_id: u64,
    provider_event_sink: Option<Arc<dyn Fn(ProviderSignal) + Send + Sync>>,
    store: Option<Arc<OrbitStore>>,
    tools: Option<ToolRegistry>,
    native_buffer_coordinator: Option<Arc<dyn NativeBufferCoordinator>>,
    skills: SkillRegistry,
    mcp: McpRegistry,
    next_action_sequence: u64,
    changes: ReviewLedger,
    ownership_id: Option<String>,
    ownership_generation: Option<u64>,
}

#[derive(Default)]
struct ChangeEvidence {
    original_content: Option<String>,
    original_revision: Option<String>,
    resulting_revision: Option<String>,
}

struct StoreDispatchAuthorizer {
    store: Arc<OrbitStore>,
    context: DispatchContext,
}

impl StoreDispatchAuthorizer {
    fn new(store: Arc<OrbitStore>) -> Self {
        Self {
            store,
            context: DispatchContext::default(),
        }
    }
}

impl DispatchAuthorizer for StoreDispatchAuthorizer {
    fn set_context(&mut self, context: DispatchContext) {
        self.context = context;
    }

    fn authorize(
        &mut self,
        receipt: &DispatchReceipt,
        request: &ProviderRequest,
        context: DispatchContext,
        now_ms: u64,
    ) -> Result<(), String> {
        let context = if context == DispatchContext::default() {
            self.context
        } else {
            context
        };
        self.store
            .authorize_dispatch(
                RequestRecord {
                    request_id: receipt.request_id.0,
                    session_id: context.session_id,
                    turn_id: context.turn_id,
                    task_id: context.task_id,
                    attempt_id: receipt.attempt_id.0,
                    network_attempt_id: receipt.network_attempt.value(),
                    provider: request.model.provider.as_str().to_owned(),
                    model: request.model.model.as_str().to_owned(),
                    lifecycle: "DispatchAuthorized".to_owned(),
                    dispatch_authorized: true,
                    quota_reservation_id: receipt.attempt_id.0,
                    partial_response: String::new(),
                    updated_at_ms: now_ms,
                },
                NetworkAttemptRecord {
                    network_attempt_id: receipt.network_attempt.value(),
                    request_id: receipt.request_id.0,
                    attempt_id: receipt.attempt_id.0,
                    provider: request.model.provider.as_str().to_owned(),
                    model: request.model.model.as_str().to_owned(),
                    state: "Authorized".to_owned(),
                    unresolved: true,
                    updated_at_ms: now_ms,
                },
                orbit_store::QuotaReservationRecord {
                    attempt_id: receipt.attempt_id.0,
                    request_id: receipt.request_id.0,
                    provider: request.model.provider.as_str().to_owned(),
                    model: request.model.model.as_str().to_owned(),
                    state: "Reserved".to_owned(),
                    unresolved: true,
                    updated_at_ms: now_ms,
                },
            )
            .map_err(|error| error.to_string())
    }

    fn mark_dispatch_boundary(
        &mut self,
        receipt: &DispatchReceipt,
        now_ms: u64,
    ) -> Result<(), String> {
        self.store
            .mark_dispatch_boundary(
                receipt.request_id.0,
                receipt.network_attempt.value(),
                now_ms,
            )
            .map_err(|error| error.to_string())
    }
}

impl AgentSessionDriver {
    pub fn new(coordinator: DomainCoordinator) -> Result<Self, RuntimeError> {
        Self::new_with_store(coordinator, None)
    }

    pub fn new_with_store(
        coordinator: DomainCoordinator,
        store: Option<Arc<OrbitStore>>,
    ) -> Result<Self, RuntimeError> {
        let mut driver = Self {
            gateway: AiGateway::new(coordinator),
            permissions: ToolPermissionEngine::new(256, 256, 512),
            journal: ToolExecutionJournal::new(512)?,
            checkpoints: CheckpointLedger::new(512)?,
            sessions: BTreeMap::new(),
            selected_session: None,
            task_sessions: BTreeMap::new(),
            task_turns: BTreeMap::new(),
            activity: VecDeque::new(),
            request_tasks: BTreeMap::new(),
            request_turns: BTreeMap::new(),
            request_models: BTreeMap::new(),
            request_attempts: BTreeMap::new(),
            request_lifecycle_sequences: BTreeMap::new(),
            request_lifecycles: BTreeMap::new(),
            last_routing: None,
            events: VecDeque::new(),
            event_capacity: 1024,
            next_session_id: 0,
            next_turn_id: 0,
            next_task_id: 0,
            provider_event_sink: None,
            store,
            tools: None,
            native_buffer_coordinator: None,
            skills: SkillRegistry::new(Vec::<PathBuf>::new()).map_err(RuntimeError::Skills)?,
            mcp: McpRegistry::default(),
            next_action_sequence: 0,
            changes: ReviewLedger::new(512).map_err(RuntimeError::Review)?,
            ownership_id: None,
            ownership_generation: None,
        };
        if let Some(store) = &driver.store {
            driver
                .gateway
                .set_dispatch_authorizer(Box::new(StoreDispatchAuthorizer::new(store.clone())));
        }
        driver.restore_from_store()?;
        Ok(driver)
    }

    pub(crate) fn store(&self) -> Option<&OrbitStore> {
        self.store.as_deref()
    }

    pub(crate) fn acquire_runtime_ownership(&mut self) -> Result<(), RuntimeError> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let owner_id = "orbit-runtime".to_owned();
        let generation = store.acquire_ownership(orbit_store::OwnershipRecord {
            owner_id: owner_id.clone(),
            worker_id: format!("process-{}", std::process::id()),
            process_id: std::process::id() as u64,
            acquired_at_ms: 0,
            heartbeat_at_ms: 0,
            released_at_ms: None,
            generation: 0,
        })?;
        self.ownership_id = Some(owner_id);
        self.ownership_generation = Some(generation);
        Ok(())
    }

    pub fn new_default() -> Result<Self, RuntimeError> {
        Self::new(DomainCoordinator::new(
            256,
            32,
            256,
            RecoveryBudget {
                max_retries: 2,
                retries_used: 0,
                max_failovers: 2,
                failovers_used: 0,
                excluded_models: BTreeSet::new(),
            },
        ))
    }

    pub fn new_default_with_store(store: Arc<OrbitStore>) -> Result<Self, RuntimeError> {
        Self::new_with_store(
            DomainCoordinator::new(
                256,
                32,
                256,
                RecoveryBudget {
                    max_retries: 2,
                    retries_used: 0,
                    max_failovers: 2,
                    failovers_used: 0,
                    excluded_models: BTreeSet::new(),
                },
            ),
            Some(store),
        )
    }

    pub fn set_tool_workspace(&mut self, boundary: WorkspaceBoundary) {
        self.tools = Some(ToolRegistry::new(boundary));
    }

    fn persist_typed_checkpoint(
        &mut self,
        task_id: TaskId,
        attempt_id: orbit_tasks::ExecutionAttemptId,
        request_id: Option<RequestId>,
        sequence: u64,
        recovery_safety: RecoverySafetyState,
        now_ms: u64,
    ) -> Result<(), RuntimeError> {
        let session_id = self
            .task_turns
            .get(&task_id)
            .map(|(session_id, _)| *session_id)
            .ok_or(RuntimeError::TaskNotFound(task_id))?;
        let session = self
            .sessions
            .get(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        let task = self.gateway.coordinator().snapshot(task_id)?;
        let checkpoint_id = CheckpointId::new(format!(
            "task-{}-attempt-{}-seq-{sequence}",
            task_id.0, attempt_id.sequence
        ))
        .map_err(|error| {
            RuntimeError::InvalidState(Box::leak(error.to_string().into_boxed_str()))
        })?;
        let model_request_ref = request_id
            .and_then(|request_id| self.request_models.get(&request_id))
            .map(|model| ModelRequestRef::new(format!("{}:{}", model.provider, model.model)))
            .transpose()
            .map_err(|error| {
                RuntimeError::InvalidState(Box::leak(error.to_string().into_boxed_str()))
            })?;
        let mut completed_actions = Vec::new();
        let mut pending_actions = Vec::new();
        for entry in self.journal.entries() {
            if entry.task_id != task_id || entry.attempt_id != attempt_id {
                continue;
            }
            match entry.status {
                JournalStatus::ConfirmedSuccess
                | JournalStatus::ConfirmedFailure
                | JournalStatus::Cancelled => completed_actions.push(entry.action_id.clone()),
                JournalStatus::Planned | JournalStatus::Started | JournalStatus::OutcomeUnknown => {
                    pending_actions.push(entry.action_id.clone())
                }
            }
        }
        let checkpoint = CheckpointMetadata {
            checkpoint_id,
            task_id,
            attempt_id,
            session_ref: session.reference.clone(),
            model_request_ref,
            sequence,
            created_at_unix_seconds: now_ms / 1_000,
            completed_actions,
            pending_actions,
            task_objective: task.instructions.clone(),
            progress: ProgressSummary {
                completed_steps: Vec::new(),
                remaining_work: vec![format!("task-state:{:?}", task.state)],
                unresolved_issues: if recovery_safety == RecoverySafetyState::RequiresReconciliation
                {
                    vec!["side-effect outcome requires reconciliation".to_owned()]
                } else {
                    Vec::new()
                },
            },
            relevant_files: Vec::<FileReference>::new(),
            context_budget: ContextBudgetMetadata {
                input_tokens: None,
                output_tokens: None,
                context_window: None,
                remaining_tokens: None,
            },
            recovery_safety,
        };
        checkpoint.validate().map_err(|error| {
            RuntimeError::InvalidState(Box::leak(error.to_string().into_boxed_str()))
        })?;
        if let Some(store) = &self.store {
            store.save_checkpoint(orbit_store::CheckpointRecord {
                checkpoint_id: checkpoint.checkpoint_id.as_str().to_owned(),
                task_id: task_id.0,
                attempt_id: attempt_id.sequence,
                session_ref: checkpoint.session_ref.as_str().to_owned(),
                sequence,
                payload_json: checkpoint_payload(&checkpoint),
                recovery_state: checkpoint_recovery_label(&checkpoint.recovery_safety).to_owned(),
                updated_at_ms: now_ms,
            })?;
        }
        self.checkpoints.insert(checkpoint)?;
        Ok(())
    }

    fn restore_from_store(&mut self) -> Result<(), RuntimeError> {
        let Some(store) = self.store.clone() else {
            return Ok(());
        };
        let sessions = store.sessions()?;
        for record in sessions {
            let preferred_model = record.selected_model.as_deref().and_then(|key| {
                key.split_once([':', '/'])
                    .and_then(|(provider, model)| parse_model_key(provider, model))
            });
            let files: Vec<StoredFile> =
                serde_json::from_str(&store.session_files(record.session_id)?)
                    .map_err(|_| StoreError::Corrupt("invalid session files".to_owned()))?;
            let mut context = ContextAssembler::new(128, 128 * 1024);
            let mut context_session = ContextSession::new(32);
            for (
                id,
                path,
                symbol,
                source,
                revision,
                required,
                priority,
                relevance,
                verified,
                tokens,
            ) in files
            {
                let file = FileReference::new(path, symbol)
                    .map_err(|_| StoreError::Corrupt("invalid file reference".to_owned()))?;
                let item = ContextItem::new(
                    id,
                    ContextPayload::FileReference(file),
                    if required {
                        ContextRequirement::Required
                    } else {
                        ContextRequirement::Optional
                    },
                    priority,
                    relevance,
                    if verified {
                        TokenCount::Verified(tokens)
                    } else {
                        TokenCount::Estimated(tokens)
                    },
                    ContextProvenance::new(source, revision)?,
                )?;
                context.add(item.clone())?;
                context_session.record(&[item]);
            }
            let mode = parse_mode(&record.mode).ok_or_else(|| {
                RuntimeError::Store(StoreError::Corrupt(format!(
                    "invalid session mode: {}",
                    record.mode
                )))
            })?;
            let id = AgentSessionId(record.session_id);
            let reference =
                crate::SessionRef::new(format!("orbit-session-{}", id.0)).map_err(|_| {
                    RuntimeError::Store(StoreError::Corrupt("invalid session reference".to_owned()))
                })?;
            self.next_session_id = self.next_session_id.max(id.0.saturating_add(1));
            let turns = store.turns(record.session_id)?;
            let mut responses = BTreeMap::new();
            let turn_map = turns
                .into_iter()
                .map(|turn| {
                    self.next_turn_id = self.next_turn_id.max(turn.turn_id.saturating_add(1));
                    responses.insert(AgentTurnId(turn.turn_id), turn.response);
                    (AgentTurnId(turn.turn_id), turn.prompt)
                })
                .collect();
            self.sessions.insert(
                id,
                RuntimeSession {
                    id,
                    reference,
                    mode,
                    preferred_model,
                    turns: turn_map,
                    context,
                    context_session,
                    responses,
                    active_task: None,
                },
            );
            if self.selected_session.is_none() {
                self.selected_session = Some(id);
            }
        }
        for record in store.requests()? {
            self.gateway.observe_persisted_request(
                record.request_id,
                record.attempt_id,
                record.network_attempt_id,
            );
            let lifecycle = parse_request_lifecycle(&record.lifecycle).ok_or_else(|| {
                RuntimeError::Store(StoreError::Corrupt(format!(
                    "invalid request lifecycle: {}",
                    record.lifecycle
                )))
            })?;
            self.request_tasks
                .insert(RequestId(record.request_id), TaskId(record.task_id));
            self.request_turns.insert(
                RequestId(record.request_id),
                (
                    AgentSessionId(record.session_id),
                    AgentTurnId(record.turn_id),
                ),
            );
            self.request_attempts.insert(
                RequestId(record.request_id),
                (record.attempt_id, record.network_attempt_id),
            );
            if let Some(model) = parse_model_key(&record.provider, &record.model) {
                self.request_models
                    .insert(RequestId(record.request_id), model);
            }
            self.request_lifecycles
                .insert(RequestId(record.request_id), lifecycle);
            self.record_turn_activity(
                AgentSessionId(record.session_id),
                AgentTurnId(record.turn_id),
                format!("Request · {lifecycle:?}"),
            );
            self.request_lifecycle_sequences
                .insert(RequestId(record.request_id), 1);
        }
        for (sequence, record) in store.journals()?.into_iter().enumerate() {
            let action_id = ActionId::new(record.action_id).map_err(|_| {
                RuntimeError::Store(StoreError::Corrupt("invalid journal action id".to_owned()))
            })?;
            let effect = match record.effect.as_str() {
                "ReadOnly" => ToolEffect::ReadOnly,
                "FileMutation" => ToolEffect::FileMutation,
                "TerminalExecution" => ToolEffect::TerminalExecution,
                "ExternalSideEffect" => ToolEffect::ExternalSideEffect,
                "UnknownEffect" => ToolEffect::UnknownEffect,
                _ => {
                    return Err(RuntimeError::Store(StoreError::Corrupt(
                        "invalid journal effect".to_owned(),
                    )));
                }
            };
            let status = match record.status.as_str() {
                "Planned" => JournalStatus::Planned,
                "Started" => JournalStatus::Started,
                "ConfirmedSuccess" => JournalStatus::ConfirmedSuccess,
                "ConfirmedFailure" => JournalStatus::ConfirmedFailure,
                "Cancelled" => JournalStatus::Cancelled,
                "OutcomeUnknown" => JournalStatus::OutcomeUnknown,
                _ => {
                    return Err(RuntimeError::Store(StoreError::Corrupt(
                        "invalid journal status".to_owned(),
                    )));
                }
            };
            let task_id = TaskId(record.task_id);
            self.next_task_id = self.next_task_id.max(record.task_id.saturating_add(1));
            let attempt_id = orbit_tasks::ExecutionAttemptId {
                task_id,
                sequence: record.attempt_id,
            };
            self.journal.restore(ToolActionRecord {
                action_id,
                task_id,
                attempt_id,
                effect: effect.clone(),
                status,
                sequence: sequence as u64,
                partial_side_effect_possible: effect != ToolEffect::ReadOnly,
            })?;
            self.next_action_sequence = self.next_action_sequence.max(sequence as u64 + 1);
        }
        let checkpoint_records = store.checkpoints()?;
        for record in store.tasks()? {
            self.next_task_id = self.next_task_id.max(record.task_id.saturating_add(1));
            let has_checkpoint = checkpoint_records
                .iter()
                .any(|checkpoint| checkpoint.task_id == record.task_id);
            if (record.unresolved_outcome && !has_checkpoint)
                || !matches!(record.state.as_str(), "Backlog" | "Ready" | "WaitingQuota")
                    && !has_checkpoint
            {
                continue;
            }
            let task_id = TaskId(record.task_id);
            let project_id = ProjectId(record.project_id.parse().map_err(|_| {
                RuntimeError::Store(StoreError::Corrupt(format!(
                    "invalid project id for task {}",
                    record.task_id
                )))
            })?);
            let mut spec = TaskSpec::new(task_id, project_id, record.title, record.instructions)?;
            spec.dependencies = record.dependencies.into_iter().map(TaskId).collect();
            if let Some(session_id) = record.session_id {
                let session = self
                    .sessions
                    .get(&AgentSessionId(session_id))
                    .ok_or_else(|| {
                        RuntimeError::Store(StoreError::Corrupt(format!(
                            "task {} references missing session {}",
                            record.task_id, session_id
                        )))
                    })?;
                spec.session = Some(session.reference.clone());
                self.task_sessions
                    .insert(task_id, AgentSessionId(session_id));
            }
            self.gateway
                .coordinator_mut()
                .create_task(spec, record.created_at_ms)?;
        }
        for (task, turn) in store.task_turns()? {
            let task = TaskId(task);
            if let Some(&session) = self.task_sessions.get(&task) {
                self.restore_binding(task, session, AgentTurnId(turn))?;
            }
        }
        for record in checkpoint_records {
            let checkpoint = parse_checkpoint_payload(&record.payload_json, &record)
                .map_err(StoreError::Corrupt)?;
            let session_id = self
                .sessions
                .values()
                .find(|session| session.reference == checkpoint.session_ref)
                .map(|session| session.id)
                .ok_or_else(|| {
                    RuntimeError::Store(StoreError::Corrupt(
                        "checkpoint references a missing session".to_owned(),
                    ))
                })?;
            if checkpoint.attempt_id.task_id != checkpoint.task_id
                || !self.task_turns.contains_key(&checkpoint.task_id)
                    && self
                        .gateway
                        .coordinator()
                        .snapshot(checkpoint.task_id)
                        .is_err()
            {
                return Err(RuntimeError::Store(StoreError::Corrupt(
                    "checkpoint references a missing task or invalid attempt".to_owned(),
                )));
            }
            let known_actions: BTreeSet<_> = self
                .journal
                .entries()
                .map(|entry| entry.action_id.clone())
                .collect();
            if checkpoint
                .completed_actions
                .iter()
                .chain(checkpoint.pending_actions.iter())
                .any(|action| !known_actions.contains(action))
            {
                return Err(RuntimeError::Store(StoreError::Corrupt(
                    "checkpoint references a missing action".to_owned(),
                )));
            }
            let _ = session_id;
            self.checkpoints.insert(checkpoint)?;
        }
        for record in store.changes()? {
            let task = TaskId(record.task_id);
            if self.task_sessions.contains_key(&task) {
                self.restore_binding(
                    task,
                    AgentSessionId(record.session_id),
                    AgentTurnId(record.turn_id),
                )?;
            }
            let action_id = ActionId::new(record.action_id).map_err(|_| {
                RuntimeError::Store(StoreError::Corrupt("invalid change action id".to_owned()))
            })?;
            let change_id = self.changes.record(ChangeRecord {
                id: 0,
                session_id: record.session_id,
                turn_id: record.turn_id,
                task_id: TaskId(record.task_id),
                attempt_id: orbit_tasks::ExecutionAttemptId {
                    task_id: TaskId(record.task_id),
                    sequence: record.attempt_id,
                },
                action_id,
                kind: parse_change_kind(&record.kind).ok_or_else(|| {
                    RuntimeError::Store(StoreError::Corrupt("invalid change kind".to_owned()))
                })?,
                origin: parse_change_origin(&record.origin).ok_or_else(|| {
                    RuntimeError::Store(StoreError::Corrupt("invalid change origin".to_owned()))
                })?,
                disposition: parse_review_disposition(&record.disposition).ok_or_else(|| {
                    RuntimeError::Store(StoreError::Corrupt(
                        "invalid review disposition".to_owned(),
                    ))
                })?,
                path: record.path,
                secondary_path: record.secondary_path,
                original_content: record.original_content,
                original_revision: record.original_revision,
                resulting_revision: record.resulting_revision,
            })?;
            if change_id != record.change_id {
                return Err(RuntimeError::Store(StoreError::Corrupt(
                    "change identity sequence is not contiguous".to_owned(),
                )));
            }
        }
        Ok(())
    }

    pub fn register_model(&mut self, record: ModelRecord) -> Result<(), RuntimeError> {
        self.gateway
            .coordinator_mut()
            .register_model(record)
            .map_err(RuntimeError::from)
    }

    pub fn register_provider(
        &mut self,
        provider: Box<dyn ProviderAdapter>,
    ) -> Result<(), RuntimeError> {
        self.gateway
            .register_provider(provider)
            .map_err(RuntimeError::from)
    }

    pub(crate) fn set_provider_event_sink(
        &mut self,
        sink: Arc<dyn Fn(ProviderSignal) + Send + Sync>,
    ) {
        self.provider_event_sink = Some(sink.clone());
        self.gateway.set_provider_event_sink(Some(sink));
    }

    pub fn grant_permission(&mut self, permission: ToolPermission) -> Result<(), RuntimeError> {
        self.permissions
            .grant(permission)
            .map_err(RuntimeError::from)
    }

    pub fn selected_session(&self) -> Option<AgentSessionId> {
        self.selected_session
    }

    pub fn execute(
        &mut self,
        command: RuntimeCommand,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        if let (Some(store), Some(owner_id), Some(generation)) =
            (&self.store, &self.ownership_id, self.ownership_generation)
        {
            store.validate_ownership(owner_id, generation)?;
        }
        match command {
            RuntimeCommand::RegisterModel { record } => {
                self.register_model(record)?;
                Ok(RuntimeCommandResult::ModelRegistered)
            }
            RuntimeCommand::RegisterProvider { provider } => {
                self.register_provider(provider)?;
                Ok(RuntimeCommandResult::ProviderRegistered)
            }
            RuntimeCommand::GrantPermission { permission } => {
                self.grant_permission(permission)?;
                Ok(RuntimeCommandResult::PermissionGranted)
            }
            RuntimeCommand::ConfigureToolWorkspace { boundary } => {
                self.set_tool_workspace(boundary);
                Ok(RuntimeCommandResult::ToolRegistryConfigured)
            }
            RuntimeCommand::ConfigureNativeBufferCoordinator { coordinator } => {
                self.native_buffer_coordinator = Some(coordinator);
                Ok(RuntimeCommandResult::NativeBufferCoordinatorConfigured)
            }
            RuntimeCommand::ConfigureSkillRoots { roots } => {
                let mut skills = SkillRegistry::new(roots)?;
                let count = skills.discover()?.len();
                self.skills = skills;
                Ok(RuntimeCommandResult::SkillsConfigured { count })
            }
            RuntimeCommand::ActivateSkill { identity } => {
                let session_id = self
                    .selected_session
                    .ok_or(RuntimeError::NoSelectedSession)?;
                let item = self.skills.activate(&identity)?;
                let item_id = item.id.clone();
                let session = self
                    .sessions
                    .get_mut(&session_id)
                    .ok_or(RuntimeError::SessionNotFound(session_id))?;
                session.context.add(item.clone())?;
                session.context_session.record(&[item]);
                Ok(RuntimeCommandResult::SkillActivated {
                    session_id,
                    item_id,
                })
            }
            RuntimeCommand::RegisterMcpServer { config } => {
                self.mcp.register(config)?;
                Ok(RuntimeCommandResult::McpServerRegistered)
            }
            RuntimeCommand::ConnectMcpServer {
                id,
                explicit_approval,
            } => {
                let state = self.mcp.connect(&id, explicit_approval)?;
                Ok(RuntimeCommandResult::McpConnectionState { id, state })
            }
            RuntimeCommand::CallLocalMcp {
                id,
                text,
                explicit_approval,
                cancelled,
                now_ms,
            } => {
                use crate::skills_mcp::McpCallOutcome;
                let store = self.store.as_ref().ok_or(RuntimeError::InvalidState(
                    "local MCP needs a durable journal",
                ))?;
                let receipt = self.mcp.prepare_call(
                    &id,
                    "echo",
                    serde_json::json!({"text":text}),
                    explicit_approval,
                )?;
                let task_id = TaskId(self.next_task_id);
                self.next_task_id = self
                    .next_task_id
                    .checked_add(1)
                    .ok_or(RuntimeError::IdentityOverflow)?;
                let attempt = orbit_tasks::ExecutionAttemptId {
                    task_id,
                    sequence: 1,
                };
                let sequence = self.next_action_sequence;
                self.next_action_sequence = sequence
                    .checked_add(1)
                    .ok_or(RuntimeError::IdentityOverflow)?;
                let action = ActionId::new(format!("local-mcp-{}-{sequence}", task_id.0))
                    .map_err(|_| RuntimeError::IdentityOverflow)?;
                let save = |status: &str| {
                    store.save_journal(JournalRecord {
                        task_id: task_id.0,
                        attempt_id: attempt.sequence,
                        action_id: action.as_str().to_owned(),
                        status: status.to_owned(),
                        durable_intent: true,
                        effect: "ReadOnly".into(),
                        updated_at_ms: now_ms,
                    })
                };
                self.journal.record(
                    ToolActionRecord::planned(
                        action.clone(),
                        task_id,
                        attempt,
                        ToolEffect::ReadOnly,
                        sequence,
                    )
                    .with_partial_side_effect(false),
                )?;
                save("Started")?;
                self.journal
                    .transition(&action, &task_id, &attempt, JournalStatus::Started)?;
                let outcome = self.mcp.finish_local(&receipt, cancelled)?;
                let status = match &outcome {
                    McpCallOutcome::Success(_) => JournalStatus::ConfirmedSuccess,
                    McpCallOutcome::Cancelled => JournalStatus::Cancelled,
                    McpCallOutcome::Failed(_) => JournalStatus::ConfirmedFailure,
                    _ => JournalStatus::OutcomeUnknown,
                };
                save(&format!("{status:?}"))?;
                self.journal
                    .transition(&action, &task_id, &attempt, status)?;
                Ok(RuntimeCommandResult::LocalMcpFinished {
                    action_id: action.as_str().to_owned(),
                    outcome,
                })
            }
            RuntimeCommand::CreateSession { mode } => self.create_session(mode),
            RuntimeCommand::SelectSession { session_id } => self.select_session(session_id),
            RuntimeCommand::PreferModel { session_id, model } => {
                if let Some(key) = &model
                    && !self
                        .gateway
                        .coordinator()
                        .model_registry()
                        .list()
                        .any(|record| &record.key == key)
                {
                    return Err(RuntimeError::InvalidState("Unknown model"));
                }
                let session = self
                    .sessions
                    .get_mut(&session_id)
                    .ok_or(RuntimeError::SessionNotFound(session_id))?;
                if let Some(store) = &self.store {
                    store.save_session_model(
                        session_id.0,
                        model.as_ref().map(ToString::to_string),
                    )?;
                }
                session.preferred_model = model;
                let mode = session.mode;
                self.emit(RuntimeEvent::SessionUpdated { session_id, mode });
                Ok(RuntimeCommandResult::ModelPreferenceUpdated)
            }
            RuntimeCommand::SetMode { session_id, mode } => self.set_mode(session_id, mode),
            RuntimeCommand::SubmitPrompt {
                session_id,
                prompt,
                now_ms,
            } => self.submit_prompt(session_id, prompt, now_ms),
            RuntimeCommand::AttachContext { session_id, item } => {
                self.attach_context(session_id, item)
            }
            RuntimeCommand::RemoveContext {
                session_id,
                item_id,
            } => self.remove_context(session_id, item_id),
            RuntimeCommand::EnqueueTask {
                session_id,
                project_id,
                title,
                instructions,
                now_ms,
            } => self.enqueue_task(session_id, project_id, title, instructions, now_ms),
            RuntimeCommand::DispatchTurn {
                session_id,
                turn_id,
                model,
                now_ms,
            } => {
                let session = self
                    .sessions
                    .get(&session_id)
                    .ok_or(RuntimeError::SessionNotFound(session_id))?;
                if self.selected_session != Some(session_id)
                    || session.preferred_model.as_ref() != Some(&model)
                    || !session.mode.allows_task_start()
                {
                    return Err(RuntimeError::InvalidState("Session or model changed"));
                }
                let task = self
                    .task_turns
                    .iter()
                    .find_map(|(task, pair)| (*pair == (session_id, turn_id)).then_some(*task))
                    .ok_or(RuntimeError::NoEligibleTask)?;
                let record = self
                    .gateway
                    .coordinator()
                    .model_registry()
                    .get(&model)
                    .ok_or(RuntimeError::InvalidState("Model unavailable"))?;
                let window = record
                    .context_limit
                    .ok_or(RuntimeError::InvalidState("Missing context limit"))?;
                let output = record
                    .output_limit
                    .ok_or(RuntimeError::InvalidState("Missing output limit"))?
                    .min(1024);
                if output == 0 || self.store.is_none() {
                    return Err(RuntimeError::InvalidState("Durable dispatch unavailable"));
                }
                self.start_eligible_task(window, output, 256, now_ms, Some((task, model)))
            }
            RuntimeCommand::StartEligibleTask {
                context_window,
                reserved_output,
                safety_margin,
                now_ms,
            } => self.start_eligible_task(
                context_window,
                reserved_output,
                safety_margin,
                now_ms,
                None,
            ),
            RuntimeCommand::PauseTask { now_ms } => self.pause_task(now_ms),
            RuntimeCommand::ResumeTask { now_ms } => self.resume_task(now_ms),
            RuntimeCommand::CancelSessionRequest {
                session_id,
                request_id,
                now_ms,
            } => {
                let task = self
                    .gateway
                    .coordinator()
                    .active_binding()
                    .ok_or(RuntimeError::NoEligibleTask)?
                    .task_id;
                if self.request_tasks.get(&request_id) != Some(&task)
                    || self.request_turns.get(&request_id).map(|pair| pair.0) != Some(session_id)
                    || self
                        .request_lifecycles
                        .get(&request_id)
                        .is_none_or(|state| state.is_terminal())
                {
                    return Err(RuntimeError::InvalidState("stale cancellation request"));
                }
                self.gateway.request_cancellation(request_id, now_ms)?;
                self.persist_task_snapshot(task, true, now_ms)?;
                self.emit(RuntimeEvent::TaskUpdated {
                    task_id: task,
                    state: TaskState::Running,
                });
                Ok(RuntimeCommandResult::CancellationRequested { task_id: task })
            }
            RuntimeCommand::RequestCancellation { now_ms } => self.request_cancellation(now_ms),
            RuntimeCommand::ApproveAction {
                request,
                approval_id,
                expires_at_ms,
                now_ms,
            } => self.approve_action(request, approval_id, expires_at_ms, now_ms),
            RuntimeCommand::DenyAction { request, now_ms } => self.deny_action(request, now_ms),
            RuntimeCommand::ExecuteTool {
                request,
                approval_id,
                operation,
                now_ms,
            } => self.execute_tool(
                request,
                approval_id,
                operation,
                now_ms,
                ToolInvocation::Agent,
            ),
            RuntimeCommand::ExecuteUserCommand {
                request,
                approval_id,
                operation,
                now_ms,
            } => self.execute_tool(
                request,
                approval_id,
                operation,
                now_ms,
                ToolInvocation::ExplicitCommand,
            ),
            RuntimeCommand::InspectChanges => Ok(RuntimeCommandResult::Changes {
                changes: self.changes.entries().cloned().collect(),
            }),
            RuntimeCommand::UndoChange {
                change_id,
                request,
                approval_id,
                now_ms,
            } => self.undo_change(change_id, request, approval_id, now_ms),
            RuntimeCommand::ReviewChange {
                change_id,
                decision,
                request,
                approval_id,
                now_ms,
            } => self.review_change(change_id, decision, request, approval_id, now_ms),
            RuntimeCommand::AcceptStreamEvent { event } => self.accept_stream_event(event),
            RuntimeCommand::Inspect => Ok(RuntimeCommandResult::Inspection {
                read_model: self.read_model(),
            }),
        }
    }

    pub fn drain_events(&mut self, limit: usize) -> Vec<RuntimeEvent> {
        let count = limit.min(self.events.len());
        self.events.drain(..count).collect()
    }

    pub fn read_model(&self) -> RuntimeReadModel {
        let coordinator = self.gateway.coordinator();
        let models = coordinator
            .model_registry()
            .list()
            .filter(|record| self.gateway.permits_turn(&record.key, true, None))
            .cloned()
            .collect();
        let usage = coordinator.usage_summary().ok();
        let observatory = ObservatoryModel::snapshot(coordinator.model_registry()).ok();
        let request_lifecycle = self
            .request_lifecycles
            .iter()
            .next_back()
            .map(|(_, lifecycle)| *lifecycle);
        let sessions = self
            .sessions
            .values()
            .map(|session| AgentSessionReadModel {
                latest_request: self
                    .request_lifecycles
                    .iter()
                    .rev()
                    .find_map(|(id, state)| {
                        (self.request_turns.get(id).map(|pair| pair.0) == Some(session.id))
                            .then_some((*id, *state))
                    }),
                files: session.context.file_references(),
                preferred_model: session.preferred_model.clone(),
                id: session.id,
                mode: session.mode,
                turn_count: session.turns.len(),
                active_task: session.active_task,
                turns: session
                    .turns
                    .iter()
                    .map(|(id, prompt)| AgentTurnReadModel {
                        activity: self
                            .activity
                            .iter()
                            .filter(|(s, t, _)| *s == session.id && t == id)
                            .map(|(_, _, line)| line.clone())
                            .collect(),
                        id: *id,
                        prompt: prompt.clone(),
                        response: session.responses.get(id).cloned().unwrap_or_default(),
                    })
                    .collect(),
            })
            .collect();
        RuntimeReadModel {
            selected_session: self.selected_session,
            sessions,
            models,
            last_routing: self.last_routing.clone(),
            task_queue: coordinator.task_read_model(),
            observatory,
            request_lifecycle,
            usage,
            permission_audits: self.permissions.audits().cloned().collect(),
            journal_entries: self.journal.len(),
            checkpoint_entries: self.checkpoints.len(),
            changes: self.changes.entries().cloned().collect(),
            skills: self.skills.records().cloned().collect(),
            mcp_servers: self.mcp.servers().cloned().collect(),
        }
    }

    fn create_session(&mut self, mode: AgentMode) -> Result<RuntimeCommandResult, RuntimeError> {
        let id = AgentSessionId(self.next_session_id);
        self.next_session_id = self
            .next_session_id
            .checked_add(1)
            .ok_or(RuntimeError::IdentityOverflow)?;
        let reference = crate::SessionRef::new(format!("orbit-session-{}", id.0))
            .map_err(|_| RuntimeError::InvalidState("session identity"))?;
        if let Some(store) = &self.store {
            store.save_session(SessionRecord {
                session_id: id.0,
                mode: mode_label(mode).to_owned(),
                selected_model: None,
                summary: None,
                created_at_ms: 0,
                updated_at_ms: 0,
            })?;
        }
        self.sessions.insert(
            id,
            RuntimeSession {
                id,
                reference,
                mode,
                preferred_model: None,
                turns: BTreeMap::new(),
                context: ContextAssembler::new(128, 128 * 1024),
                context_session: ContextSession::new(32),
                responses: BTreeMap::new(),
                active_task: None,
            },
        );
        self.selected_session = Some(id);
        self.emit(RuntimeEvent::SessionUpdated {
            session_id: id,
            mode,
        });
        Ok(RuntimeCommandResult::SessionCreated { session_id: id })
    }

    fn select_session(
        &mut self,
        session_id: AgentSessionId,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let session = self
            .sessions
            .get(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        if session.active_task.is_some() && self.selected_session != Some(session_id) {
            return Err(RuntimeError::Unsupported(
                "cannot switch from active session",
            ));
        }
        self.selected_session = Some(session_id);
        Ok(RuntimeCommandResult::SessionSelected { session_id })
    }

    fn set_mode(
        &mut self,
        session_id: AgentSessionId,
        mode: AgentMode,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let session = self
            .sessions
            .get_mut(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        if session.active_task.is_some() && !mode.allows_task_start() {
            return Err(RuntimeError::ModeDenied(mode));
        }
        if let Some(store) = &self.store {
            store.save_session(SessionRecord {
                session_id: session_id.0,
                mode: mode_label(mode).to_owned(),
                selected_model: session.preferred_model.as_ref().map(ToString::to_string),
                summary: None,
                created_at_ms: 0,
                updated_at_ms: 0,
            })?;
        }
        session.mode = mode;
        self.emit(RuntimeEvent::SessionUpdated { session_id, mode });
        Ok(RuntimeCommandResult::ModeChanged { session_id, mode })
    }

    fn submit_prompt(
        &mut self,
        session_id: Option<AgentSessionId>,
        prompt: String,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let session_id = session_id
            .or(self.selected_session)
            .ok_or(RuntimeError::NoSelectedSession)?;
        if prompt.trim().is_empty() {
            return Err(RuntimeError::InvalidPrompt);
        }
        let turn_id = AgentTurnId(self.next_turn_id);
        self.next_turn_id = self
            .next_turn_id
            .checked_add(1)
            .ok_or(RuntimeError::IdentityOverflow)?;
        let item = ContextItem::new(
            format!("turn:{}", turn_id.0),
            ContextPayload::TaskObjective(prompt.clone()),
            ContextRequirement::Required,
            100,
            100,
            TokenCount::Estimated(((prompt.len() as u64) / 4).max(1)),
            ContextProvenance::new(format!("session:{}", session_id.0), None)?,
        )?;
        let mode = {
            let session = self
                .sessions
                .get_mut(&session_id)
                .ok_or(RuntimeError::SessionNotFound(session_id))?;
            session.context.add(item.clone())?;
            session.context_session.record(&[item]);
            session.turns.insert(turn_id, prompt.clone());
            session.responses.insert(turn_id, String::new());
            session.mode
        };
        if let Some(store) = &self.store {
            store.save_turn(TurnRecord {
                session_id: session_id.0,
                turn_id: turn_id.0,
                prompt: prompt.clone(),
                response: String::new(),
                state: if matches!(mode, AgentMode::Ask) {
                    "Prompted".to_owned()
                } else {
                    "Queued".to_owned()
                },
                created_at_ms: now_ms,
                updated_at_ms: now_ms,
            })?;
        }
        let task_id = if matches!(mode, AgentMode::Ask) {
            None
        } else {
            Some(self.create_task_for_session(
                session_id,
                ProjectId(0),
                prompt.clone(),
                prompt,
                Some(turn_id),
                now_ms,
            )?)
        };
        if let Some(task_id) = task_id {
            self.task_turns.insert(task_id, (session_id, turn_id));
            self.record_activity(task_id, format!("{mode:?} · queued"));
        }
        self.emit(RuntimeEvent::TurnUpdated {
            session_id,
            turn_id,
        });
        Ok(RuntimeCommandResult::PromptAccepted {
            session_id,
            turn_id,
            task_id,
        })
    }

    fn attach_context(
        &mut self,
        session_id: AgentSessionId,
        item: ContextItem,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let session = self
            .sessions
            .get_mut(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        if let Some(store) = &self.store
            && matches!(&item.payload, ContextPayload::FileReference(_))
        {
            edit_session_files(store, session, |context| Ok(context.add(item.clone())?))?;
        } else {
            session.context.add(item.clone())?;
        }
        session.context_session.record(&[item]);
        Ok(RuntimeCommandResult::ContextUpdated { session_id })
    }

    fn remove_context(
        &mut self,
        session_id: AgentSessionId,
        item_id: ContextItemId,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let session = self
            .sessions
            .get_mut(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        if let Some(store) = &self.store
            && session
                .context
                .file_references()
                .iter()
                .any(|(id, _)| id == &item_id)
        {
            edit_session_files(store, session, |context| {
                context
                    .remove(&item_id)
                    .then_some(())
                    .ok_or(RuntimeError::Unsupported("context item not found"))
            })?;
        } else if !session.context.remove(&item_id) {
            return Err(RuntimeError::Unsupported("context item not found"));
        }
        Ok(RuntimeCommandResult::ContextUpdated { session_id })
    }

    fn enqueue_task(
        &mut self,
        session_id: AgentSessionId,
        project_id: ProjectId,
        title: String,
        instructions: String,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let mode = self
            .sessions
            .get(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?
            .mode;
        if matches!(mode, AgentMode::Ask) {
            return Err(RuntimeError::ModeDenied(mode));
        }
        let task_id = self.create_task_for_session(
            session_id,
            project_id,
            title,
            instructions,
            None,
            now_ms,
        )?;
        let snapshot = self.gateway.coordinator().snapshot(task_id)?;
        Ok(RuntimeCommandResult::TaskEnqueued { snapshot })
    }

    fn create_task_for_session(
        &mut self,
        session_id: AgentSessionId,
        project_id: ProjectId,
        title: String,
        instructions: String,
        turn: Option<AgentTurnId>,
        now_ms: u64,
    ) -> Result<TaskId, RuntimeError> {
        let task_id = TaskId(self.next_task_id);
        self.next_task_id = self
            .next_task_id
            .checked_add(1)
            .ok_or(RuntimeError::IdentityOverflow)?;
        let session_ref = self
            .sessions
            .get(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?
            .reference
            .clone();
        let mut spec = TaskSpec::new(task_id, project_id, title, instructions)?;
        spec.session = Some(session_ref);
        if let Some(store) = &self.store {
            store.save_task(TaskRecord {
                task_id: task_id.0,
                session_id: Some(session_id.0),
                project_id: project_id.0.to_string(),
                title: spec.title.clone(),
                instructions: spec.instructions.clone(),
                state: "Intent".to_owned(),
                queue_order: task_id.0,
                dependencies: Vec::new(),
                unresolved_outcome: true,
                created_at_ms: now_ms,
                updated_at_ms: now_ms,
            })?;
        }
        self.gateway.coordinator_mut().create_task(spec, now_ms)?;
        if let Some(store) = &self.store {
            store.save_task_with_turn(
                TaskRecord {
                    task_id: task_id.0,
                    session_id: Some(session_id.0),
                    project_id: project_id.0.to_string(),
                    title: self.gateway.coordinator().snapshot(task_id)?.title,
                    instructions: self.gateway.coordinator().snapshot(task_id)?.instructions,
                    state: "Backlog".to_owned(),
                    queue_order: task_id.0,
                    dependencies: Vec::new(),
                    unresolved_outcome: false,
                    created_at_ms: now_ms,
                    updated_at_ms: now_ms,
                },
                turn.map(|id| id.0),
            )?;
        }
        self.task_sessions.insert(task_id, session_id);
        self.sessions
            .get_mut(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?
            .active_task = Some(task_id);
        self.emit(RuntimeEvent::TaskUpdated {
            task_id,
            state: TaskState::Backlog,
        });
        Ok(task_id)
    }

    fn persist_task_snapshot(
        &self,
        task_id: TaskId,
        unresolved_outcome: bool,
        now_ms: u64,
    ) -> Result<(), RuntimeError> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let snapshot = self.gateway.coordinator().snapshot(task_id)?;
        let session_id = self.task_sessions.get(&task_id).copied().map(|id| id.0);
        store.save_task(TaskRecord {
            task_id: snapshot.id.0,
            session_id,
            project_id: snapshot.project_id.0.to_string(),
            title: snapshot.title,
            instructions: snapshot.instructions,
            state: format!("{:?}", snapshot.state),
            queue_order: snapshot.queue_order,
            dependencies: snapshot.dependencies.into_iter().map(|id| id.0).collect(),
            unresolved_outcome,
            created_at_ms: snapshot.created_at_ms,
            updated_at_ms: now_ms.max(snapshot.updated_at_ms),
        })?;
        Ok(())
    }

    fn start_eligible_task(
        &mut self,
        context_window: u64,
        reserved_output: u64,
        safety_margin: u64,
        now_ms: u64,
        explicit: Option<(TaskId, ModelKey)>,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        if let Some(session_id) = self.selected_session {
            let mode = self
                .sessions
                .get(&session_id)
                .ok_or(RuntimeError::SessionNotFound(session_id))?
                .mode;
            if !mode.allows_task_start() {
                return Err(RuntimeError::ModeDenied(mode));
            }
        }
        let budget = crate::ContextBudget::new(context_window, reserved_output, safety_margin)?;
        let authorization = if let Some((task, key)) = &explicit {
            let prompt = self
                .task_turns
                .get(task)
                .and_then(|(session, turn)| self.sessions.get(session)?.turns.get(turn))
                .ok_or(RuntimeError::NoEligibleTask)?;
            Some(self.gateway.bind_turn(key, prompt.as_bytes()).ok_or(
                RuntimeError::InvalidState("Provider authorization unavailable for this turn"),
            )?)
        } else {
            None
        };
        let binding = if let Some((task, _)) = &explicit {
            self.gateway.coordinator_mut().start_task(*task, now_ms)?
        } else {
            self.gateway
                .coordinator_mut()
                .start_next(now_ms)?
                .ok_or(RuntimeError::NoEligibleTask)?
        };
        let task_id = binding.task_id;
        let attempt = binding.attempt;
        self.persist_task_snapshot(task_id, true, now_ms)?;
        let session_id = *self
            .task_sessions
            .get(&task_id)
            .ok_or(RuntimeError::TaskNotFound(task_id))?;
        let session = self
            .sessions
            .get(&session_id)
            .ok_or(RuntimeError::SessionNotFound(session_id))?;
        if !session.mode.allows_task_start() {
            return Err(RuntimeError::ModeDenied(session.mode));
        }
        let selection = match session.context.select(&budget) {
            Ok(selection) => selection,
            Err(error) => {
                self.gateway
                    .coordinator_mut()
                    .fail(FailureReason::InvalidRequest, now_ms)?;
                self.persist_task_snapshot(task_id, false, now_ms)?;
                self.emit(RuntimeEvent::TaskUpdated {
                    task_id,
                    state: TaskState::Failed,
                });
                return Err(RuntimeError::Context(error));
            }
        };
        let mut routing_request = RoutingRequest::default();
        if let Some((_, key)) = &explicit {
            routing_request
                .required_capabilities
                .insert(orbit_models::Capability::Chat);
            routing_request.excluded_models.extend(
                self.gateway
                    .coordinator()
                    .model_registry()
                    .list()
                    .filter(|record| &record.key != key)
                    .map(|record| record.key.clone()),
            );
        }
        if let Some(key) = &session.preferred_model {
            routing_request.mode = orbit_models::RoutingMode::ExplicitPreferred;
            routing_request.preferred_model = Some(key.clone());
        }
        routing_request.input_tokens = selection.total_tokens();
        routing_request.excluded_models.extend(
            self.gateway
                .coordinator()
                .model_registry()
                .list()
                .filter(|model| {
                    !self
                        .gateway
                        .permits_turn(&model.key, explicit.is_some(), None)
                })
                .map(|model| model.key.clone()),
        );
        routing_request.output_tokens = reserved_output;
        routing_request.now_ms = now_ms;
        let routing = self.gateway.coordinator().route(&routing_request);
        self.last_routing = Some(routing.clone());
        let Some(model) = routing.selected.clone() else {
            if matches!(routing.state, orbit_models::RoutingState::WaitingForQuota) {
                self.gateway.coordinator_mut().begin_quota_wait(now_ms)?;
                self.persist_task_snapshot(task_id, false, now_ms)?;
                self.emit(RuntimeEvent::TaskUpdated {
                    task_id,
                    state: TaskState::WaitingQuota,
                });
                return Ok(RuntimeCommandResult::TaskWaiting { task_id, routing });
            }
            self.gateway
                .coordinator_mut()
                .fail(FailureReason::ProviderUnavailable, now_ms)?;
            self.persist_task_snapshot(task_id, false, now_ms)?;
            self.emit(RuntimeEvent::TaskUpdated {
                task_id,
                state: TaskState::Failed,
            });
            return Err(RuntimeError::NoEligibleModel(routing));
        };
        let &(owner, turn_id) = self
            .task_turns
            .get(&task_id)
            .ok_or(RuntimeError::InvalidState("task has no originating turn"))?;
        let prompt = session
            .turns
            .get(&turn_id)
            .filter(|_| owner == session_id)
            .ok_or(RuntimeError::InvalidState("invalid task turn binding"))?;
        self.gateway.set_dispatch_context(DispatchContext {
            session_id: session_id.0,
            turn_id: turn_id.0,
            task_id: task_id.0,
        });
        if let Some(store) = &self.store {
            store.integrity_check()?;
        }
        let result = self.gateway.dispatch_turn(
            task_id,
            model,
            prompt.as_bytes().to_vec(),
            routing_request,
            now_ms,
            authorization,
        );
        match result {
            Ok(request) => {
                self.request_tasks.insert(request.request_id, task_id);
                self.request_turns
                    .insert(request.request_id, (session_id, turn_id));
                self.request_models
                    .insert(request.request_id, request.model.clone());
                self.request_attempts.insert(
                    request.request_id,
                    (request.attempt_id.0, request.network_attempt.value()),
                );
                self.request_lifecycles
                    .insert(request.request_id, RequestLifecycle::Started);
                self.request_lifecycle_sequences
                    .insert(request.request_id, 2);
                self.persist_request_lifecycle(
                    request.request_id,
                    RequestLifecycle::Started,
                    String::new(),
                    now_ms,
                )?;
                self.persist_typed_checkpoint(
                    task_id,
                    attempt,
                    Some(request.request_id),
                    0,
                    RecoverySafetyState::Prepared,
                    now_ms,
                )?;
                self.persist_task_snapshot(task_id, true, now_ms)?;
                self.emit(RuntimeEvent::RequestLifecycle {
                    request_id: request.request_id,
                    lifecycle: RequestLifecycle::Started,
                });
                for event in self.gateway.drain_provider_events() {
                    self.accept_stream_event(event)?;
                }
                Ok(RuntimeCommandResult::TaskStarted {
                    task_id,
                    attempt,
                    request,
                    routing,
                })
            }
            Err(error @ GatewayError::ProviderNotRegistered(_))
            | Err(error @ GatewayError::DispatchRejected(_))
            | Err(error @ GatewayError::Provider(crate::ProviderError::Rejected)) => {
                self.gateway
                    .coordinator_mut()
                    .fail(FailureReason::ProviderUnavailable, now_ms)?;
                self.persist_task_snapshot(task_id, false, now_ms)?;
                self.emit(RuntimeEvent::TaskUpdated {
                    task_id,
                    state: TaskState::Failed,
                });
                Err(RuntimeError::Gateway(error))
            }
            Err(error) => Err(RuntimeError::Gateway(error)),
        }
    }

    fn pause_task(&mut self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeError> {
        self.gateway.coordinator_mut().pause(now_ms)?;
        self.changed_active_task(now_ms)
    }

    fn resume_task(&mut self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeError> {
        self.gateway.coordinator_mut().resume(now_ms)?;
        self.changed_active_task(now_ms)
    }

    fn changed_active_task(&mut self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeError> {
        let task_id = self
            .gateway
            .coordinator()
            .active_binding()
            .map(|binding| binding.task_id)
            .ok_or(RuntimeError::NoEligibleTask)?;
        self.persist_task_snapshot(task_id, false, now_ms)?;
        Ok(RuntimeCommandResult::TaskStateChanged {
            snapshot: self.gateway.coordinator().snapshot(task_id)?,
        })
    }

    fn request_cancellation(&mut self, now_ms: u64) -> Result<RuntimeCommandResult, RuntimeError> {
        let task_id = self
            .gateway
            .coordinator()
            .active_binding()
            .map(|binding| binding.task_id)
            .ok_or(RuntimeError::NoEligibleTask)?;
        if let Some((request_id, _)) = self
            .request_tasks
            .iter()
            .find(|(_, mapped_task)| **mapped_task == task_id)
        {
            self.gateway.request_cancellation(*request_id, now_ms)?;
        } else {
            self.gateway
                .coordinator_mut()
                .request_cancellation(now_ms)?;
        }
        self.persist_task_snapshot(task_id, true, now_ms)?;
        self.emit(RuntimeEvent::TaskUpdated {
            task_id,
            state: TaskState::Running,
        });
        Ok(RuntimeCommandResult::CancellationRequested { task_id })
    }

    fn approve_action(
        &mut self,
        request: ToolRequest,
        approval_id: ApprovalId,
        expires_at_ms: u64,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let mode = self.mode_for_task(request.task_id)?;
        let (mut decision, mut reason) = (
            PermissionDecision::Allow,
            PermissionReason::ExplicitApproval,
        );
        if !mode.allows_tool(request.kind) {
            decision = PermissionDecision::Deny;
            reason = PermissionReason::LocalFirstPolicy;
        } else if expires_at_ms <= now_ms {
            decision = PermissionDecision::Deny;
            reason = PermissionReason::ApprovalExpired;
        } else {
            self.permissions
                .issue_approval(approval_id, &request, expires_at_ms)?;
        }
        self.emit(RuntimeEvent::PermissionDecision {
            task_id: request.task_id,
            decision,
            reason,
        });
        Ok(RuntimeCommandResult::PermissionChecked { decision, reason })
    }

    fn deny_action(
        &mut self,
        request: ToolRequest,
        _now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let _ = self.mode_for_task(request.task_id)?;
        let decision = PermissionDecision::Deny;
        let reason = PermissionReason::ApprovalMissing;
        self.emit(RuntimeEvent::PermissionDecision {
            task_id: request.task_id,
            decision,
            reason,
        });
        Ok(RuntimeCommandResult::PermissionChecked { decision, reason })
    }

    fn native_buffer_operation(operation: &ToolOperation) -> bool {
        matches!(
            operation,
            ToolOperation::ReadFile { .. }
                | ToolOperation::InspectMetadata { .. }
                | ToolOperation::CreateFile { .. }
                | ToolOperation::EditFile { .. }
                | ToolOperation::ApplyPatch { .. }
                | ToolOperation::Rename { .. }
                | ToolOperation::CreateDirectory { .. }
                | ToolOperation::Delete { .. }
        )
    }

    fn execute_tool_operation(
        &self,
        registry: &ToolRegistry,
        operation: ToolOperation,
        user_controlled_command: bool,
    ) -> ToolResult {
        if Self::native_buffer_operation(&operation) {
            if let Some(coordinator) = &self.native_buffer_coordinator {
                return coordinator.execute(operation);
            }
        }
        if user_controlled_command {
            if let ToolOperation::ExecuteCommand(spec) = operation {
                return registry.execute_user_command(spec);
            }
        }
        registry.execute(operation)
    }

    fn execute_tool(
        &mut self,
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        operation: ToolOperation,
        now_ms: u64,
        invocation: ToolInvocation,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let Some(registry) = self.tools.clone() else {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Unavailable,
                    "no active workspace tool registry",
                ),
            });
        };
        if request.kind != operation.kind()
            || request.workspace != registry.root().display().to_string()
            || request.target != operation.target()
        {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Denied,
                    "tool request identity does not match the operation",
                ),
            });
        }
        let mode = self.mode_for_task(request.task_id)?;
        if !mode.allows_tool(request.kind) {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(ToolOutcome::Denied, "mode denies this tool"),
            });
        }
        let (decision, reason) =
            self.permissions
                .revalidate(&request, approval_id.as_ref(), now_ms);
        self.emit(RuntimeEvent::PermissionDecision {
            task_id: request.task_id,
            decision,
            reason,
        });
        if decision != PermissionDecision::Allow {
            let outcome = if decision == PermissionDecision::RequireApproval {
                ToolOutcome::ApprovalRequired
            } else {
                ToolOutcome::Denied
            };
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(outcome, format!("permission denied: {reason:?}")),
            });
        }
        let effect = request.kind.effect();
        if effect != ToolEffect::ReadOnly && self.store.is_none() {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Unavailable,
                    "durable store is required before a mutating tool can execute",
                ),
            });
        }
        if effect == ToolEffect::FileMutation && self.native_buffer_coordinator.is_none() {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Unavailable,
                    "native editor buffer coordinator is not registered",
                ),
            });
        }
        if effect != ToolEffect::ReadOnly && !self.task_turns.contains_key(&request.task_id) {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Unavailable,
                    "mutating tool requires a task bound to a conversation turn",
                ),
            });
        }
        let sequence = self.next_action_sequence;
        self.next_action_sequence = self
            .next_action_sequence
            .checked_add(1)
            .ok_or(RuntimeError::IdentityOverflow)?;
        let planned = ToolActionRecord::planned(
            request.action_id.clone(),
            request.task_id,
            request.attempt_id,
            effect.clone(),
            sequence,
        )
        .with_partial_side_effect(effect != ToolEffect::ReadOnly);
        if let Some(store) = &self.store {
            store.save_journal(JournalRecord {
                task_id: request.task_id.0,
                attempt_id: request.attempt_id.sequence,
                action_id: request.action_id.as_str().to_owned(),
                status: "Planned".to_owned(),
                durable_intent: true,
                effect: format!("{effect:?}"),
                updated_at_ms: now_ms,
            })?;
        }
        self.journal.record(planned)?;
        self.journal.transition(
            &request.action_id,
            &request.task_id,
            &request.attempt_id,
            JournalStatus::Started,
        )?;
        if let Some(store) = &self.store {
            store.save_journal(JournalRecord {
                task_id: request.task_id.0,
                attempt_id: request.attempt_id.sequence,
                action_id: request.action_id.as_str().to_owned(),
                status: "Started".to_owned(),
                durable_intent: true,
                effect: format!("{effect:?}"),
                updated_at_ms: now_ms,
            })?;
        }
        let operation_for_review = operation.clone();
        let mut evidence = if effect != ToolEffect::ReadOnly {
            self.capture_change_evidence(&registry, &operation_for_review)
        } else {
            ChangeEvidence::default()
        };
        let result = self.execute_tool_operation(
            &registry,
            operation,
            invocation == ToolInvocation::ExplicitCommand,
        );
        if result.outcome == ToolOutcome::Success {
            evidence.resulting_revision = match &result.value {
                crate::ToolValue::Bytes { sha256, .. } => Some(sha256.clone()),
                _ => evidence.resulting_revision,
            };
            if let ToolOperation::Rename { to, .. } = &operation_for_review {
                evidence.resulting_revision = match self
                    .execute_tool_operation(
                        &registry,
                        ToolOperation::InspectMetadata { path: to.clone() },
                        false,
                    )
                    .value
                {
                    crate::ToolValue::Metadata(metadata) => metadata.sha256,
                    _ => None,
                };
            }
        }
        if result.outcome == ToolOutcome::Success && effect != ToolEffect::ReadOnly {
            if self
                .record_change(
                    &request,
                    &operation_for_review,
                    evidence,
                    now_ms,
                    invocation,
                )
                .is_err()
            {
                self.journal.transition(
                    &request.action_id,
                    &request.task_id,
                    &request.attempt_id,
                    JournalStatus::OutcomeUnknown,
                )?;
                let unknown = ToolResult {
                    outcome: ToolOutcome::OutcomeUnknown,
                    message: "side effect completed but review persistence is unresolved"
                        .to_owned(),
                    value: result.value,
                };
                self.emit(RuntimeEvent::ToolCompleted {
                    task_id: request.task_id,
                    action_id: request.action_id.clone(),
                    outcome: unknown.outcome,
                });
                return Ok(RuntimeCommandResult::ToolExecuted {
                    task_id: request.task_id,
                    action_id: request.action_id,
                    result: unknown,
                });
            }
        }
        let status = match result.outcome {
            ToolOutcome::Success => JournalStatus::ConfirmedSuccess,
            ToolOutcome::Cancelled => JournalStatus::Cancelled,
            ToolOutcome::TimedOut | ToolOutcome::OutcomeUnknown => JournalStatus::OutcomeUnknown,
            ToolOutcome::Denied
            | ToolOutcome::ApprovalRequired
            | ToolOutcome::Failed
            | ToolOutcome::Conflict
            | ToolOutcome::Unavailable => JournalStatus::ConfirmedFailure,
        };
        if let Some(store) = &self.store {
            if store
                .save_journal(JournalRecord {
                    task_id: request.task_id.0,
                    attempt_id: request.attempt_id.sequence,
                    action_id: request.action_id.as_str().to_owned(),
                    status: format!("{status:?}"),
                    durable_intent: true,
                    effect: format!("{effect:?}"),
                    updated_at_ms: now_ms,
                })
                .is_err()
            {
                self.journal.transition(
                    &request.action_id,
                    &request.task_id,
                    &request.attempt_id,
                    JournalStatus::OutcomeUnknown,
                )?;
                let unknown = ToolResult {
                    outcome: ToolOutcome::OutcomeUnknown,
                    message: "side effect completed but outcome persistence is unresolved"
                        .to_owned(),
                    value: result.value,
                };
                self.emit(RuntimeEvent::ToolCompleted {
                    task_id: request.task_id,
                    action_id: request.action_id.clone(),
                    outcome: unknown.outcome,
                });
                return Ok(RuntimeCommandResult::ToolExecuted {
                    task_id: request.task_id,
                    action_id: request.action_id,
                    result: unknown,
                });
            }
        }
        self.journal.transition(
            &request.action_id,
            &request.task_id,
            &request.attempt_id,
            status,
        )?;
        self.emit(RuntimeEvent::ToolCompleted {
            task_id: request.task_id,
            action_id: request.action_id.clone(),
            outcome: result.outcome,
        });
        Ok(RuntimeCommandResult::ToolExecuted {
            task_id: request.task_id,
            action_id: request.action_id,
            result,
        })
    }

    fn record_change(
        &mut self,
        request: &ToolRequest,
        operation: &ToolOperation,
        evidence: ChangeEvidence,
        now_ms: u64,
        invocation: ToolInvocation,
    ) -> Result<(), RuntimeError> {
        let Some((session_id, turn_id)) = self.task_turns.get(&request.task_id).copied() else {
            return Err(RuntimeError::InvalidState(
                "tool change has no session turn",
            ));
        };
        let (kind, path, secondary_path, original_revision) = match operation {
            ToolOperation::CreateFile { path, .. } => {
                (ChangeKind::Added, path.display().to_string(), None, None)
            }
            ToolOperation::EditFile {
                path,
                expected_sha256,
                ..
            }
            | ToolOperation::ApplyPatch {
                path,
                expected_sha256,
                ..
            } => (
                ChangeKind::Modified,
                path.display().to_string(),
                None,
                Some(expected_sha256.clone()),
            ),
            ToolOperation::Rename { from, to } => (
                ChangeKind::Renamed,
                from.display().to_string(),
                Some(to.display().to_string()),
                None,
            ),
            ToolOperation::Delete { path } => {
                (ChangeKind::Deleted, path.display().to_string(), None, None)
            }
            _ => return Ok(()),
        };
        let change_id = self.changes.record(ChangeRecord {
            id: 0,
            session_id: session_id.0,
            turn_id: turn_id.0,
            task_id: request.task_id,
            attempt_id: request.attempt_id,
            action_id: request.action_id.clone(),
            kind,
            origin: if invocation == ToolInvocation::ReviewRollback {
                ChangeOrigin::User
            } else {
                ChangeOrigin::Agent
            },
            disposition: if invocation == ToolInvocation::ReviewRollback {
                ReviewDisposition::Accepted
            } else {
                ReviewDisposition::Pending
            },
            path,
            secondary_path,
            original_content: evidence.original_content,
            original_revision: original_revision.or(evidence.original_revision),
            resulting_revision: evidence.resulting_revision,
        })?;
        if let Some(store) = &self.store {
            let change = self.changes.get(change_id)?;
            store.save_change(StoreChangeRecord {
                change_id: change.id,
                session_id: change.session_id,
                turn_id: change.turn_id,
                task_id: change.task_id.0,
                attempt_id: change.attempt_id.sequence,
                action_id: change.action_id.as_str().to_owned(),
                kind: format!("{:?}", change.kind),
                origin: format!("{:?}", change.origin),
                disposition: format!("{:?}", change.disposition),
                path: change.path.clone(),
                secondary_path: change.secondary_path.clone(),
                original_content: change.original_content.clone(),
                original_revision: change.original_revision.clone(),
                resulting_revision: change.resulting_revision.clone(),
                updated_at_ms: now_ms,
            })?;
        }
        Ok(())
    }

    fn capture_change_evidence(
        &self,
        registry: &ToolRegistry,
        operation: &ToolOperation,
    ) -> ChangeEvidence {
        let path = match operation {
            ToolOperation::EditFile { path, .. }
            | ToolOperation::ApplyPatch { path, .. }
            | ToolOperation::Delete { path }
            | ToolOperation::Rename { from: path, .. } => path,
            ToolOperation::CreateFile { .. } | ToolOperation::CreateDirectory { .. } => {
                return ChangeEvidence::default();
            }
            _ => return ChangeEvidence::default(),
        };
        let metadata = self.execute_tool_operation(
            registry,
            ToolOperation::InspectMetadata { path: path.clone() },
            false,
        );
        let original_revision = match metadata.value {
            crate::ToolValue::Metadata(metadata) => metadata.sha256,
            _ => None,
        };
        let original_content = match self
            .execute_tool_operation(
                registry,
                ToolOperation::ReadFile { path: path.clone() },
                false,
            )
            .value
        {
            crate::ToolValue::Text(value) if value.len() <= 1024 * 1024 => Some(value),
            _ => None,
        };
        ChangeEvidence {
            original_content,
            original_revision,
            resulting_revision: None,
        }
    }

    fn review_change(
        &mut self,
        change_id: u64,
        decision: ReviewDisposition,
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let change = self.changes.get(change_id)?.clone();
        if change.disposition != ReviewDisposition::Pending {
            return Ok(RuntimeCommandResult::ChangeReviewed {
                change,
                result: ToolResult::failure(
                    ToolOutcome::Conflict,
                    "change has already received a review decision",
                ),
            });
        }
        match decision {
            ReviewDisposition::Accepted => {
                let change = self
                    .changes
                    .set_disposition(change_id, ReviewDisposition::Accepted)?;
                self.persist_change_review(&change, now_ms)?;
                self.emit(RuntimeEvent::TurnUpdated {
                    session_id: AgentSessionId(change.session_id),
                    turn_id: AgentTurnId(change.turn_id),
                });
                Ok(RuntimeCommandResult::ChangeReviewed {
                    change,
                    result: ToolResult::success("change accepted", crate::ToolValue::None),
                })
            }
            ReviewDisposition::Rejected => {
                let result = match self.undo_change(change_id, request, approval_id, now_ms)? {
                    RuntimeCommandResult::ToolExecuted { result, .. } => result,
                    _ => ToolResult::failure(
                        ToolOutcome::Unavailable,
                        "review rejection did not produce a tool result",
                    ),
                };
                let disposition = if result.outcome == ToolOutcome::Success {
                    ReviewDisposition::Rejected
                } else if result.outcome == ToolOutcome::Conflict {
                    ReviewDisposition::Conflict
                } else {
                    ReviewDisposition::Pending
                };
                let change = self.changes.set_disposition(change_id, disposition)?;
                self.persist_change_review(&change, now_ms)?;
                Ok(RuntimeCommandResult::ChangeReviewed { change, result })
            }
            ReviewDisposition::Pending | ReviewDisposition::Conflict => {
                Ok(RuntimeCommandResult::ChangeReviewed {
                    change,
                    result: ToolResult::failure(
                        ToolOutcome::Denied,
                        "review decision must be accept or reject",
                    ),
                })
            }
        }
    }

    fn undo_change(
        &mut self,
        change_id: u64,
        request: ToolRequest,
        approval_id: Option<ApprovalId>,
        now_ms: u64,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let change = self.changes.get(change_id)?.clone();
        if change.disposition != ReviewDisposition::Pending
            || request.task_id != change.task_id
            || request.attempt_id != change.attempt_id
        {
            return self.undo_conflict(request);
        }
        let Some(registry) = self.tools.clone() else {
            return Ok(RuntimeCommandResult::ToolExecuted {
                task_id: request.task_id,
                action_id: request.action_id,
                result: ToolResult::failure(
                    ToolOutcome::Unavailable,
                    "no active workspace tool registry",
                ),
            });
        };
        let path = PathBuf::from(&change.path);
        if matches!(change.kind, ChangeKind::Modified | ChangeKind::Deleted)
            && !matches!((&change.original_content,&change.original_revision),(Some(text),Some(hash)) if crate::content_revision(text)==*hash)
        {
            return self.undo_conflict(request);
        }
        let current_metadata = self.execute_tool_operation(
            &registry,
            ToolOperation::InspectMetadata { path: path.clone() },
            false,
        );
        let current_revision = match current_metadata.value.clone() {
            crate::ToolValue::Metadata(metadata) => metadata.sha256,
            _ => None,
        };
        let operation = match change.kind {
            ChangeKind::Added => {
                if current_revision != change.resulting_revision {
                    return self.undo_conflict(request);
                }
                ToolOperation::Delete { path }
            }
            ChangeKind::Modified => {
                if current_revision != change.resulting_revision {
                    return self.undo_conflict(request);
                }
                let Some(original_content) = change.original_content else {
                    return Ok(RuntimeCommandResult::ToolExecuted {
                        task_id: request.task_id,
                        action_id: request.action_id,
                        result: ToolResult::failure(
                            ToolOutcome::Unavailable,
                            "original content evidence is unavailable for safe undo",
                        ),
                    });
                };
                ToolOperation::EditFile {
                    path,
                    expected_sha256: change.resulting_revision.ok_or_else(|| {
                        RuntimeError::InvalidState("modified change has no resulting revision")
                    })?,
                    replacement: original_content,
                }
            }
            ChangeKind::Deleted => {
                if current_metadata.outcome == ToolOutcome::Success {
                    return self.undo_conflict(request);
                }
                let Some(original_content) = change.original_content else {
                    return Ok(RuntimeCommandResult::ToolExecuted {
                        task_id: request.task_id,
                        action_id: request.action_id,
                        result: ToolResult::failure(
                            ToolOutcome::Unavailable,
                            "deleted content evidence is unavailable for safe undo",
                        ),
                    });
                };
                ToolOperation::CreateFile {
                    path,
                    contents: original_content,
                }
            }
            ChangeKind::Renamed => {
                let Some(secondary_path) = change.secondary_path.clone() else {
                    return Ok(RuntimeCommandResult::ToolExecuted {
                        task_id: request.task_id,
                        action_id: request.action_id,
                        result: ToolResult::failure(
                            ToolOutcome::Unavailable,
                            "renamed change has no destination evidence",
                        ),
                    });
                };
                let destination = PathBuf::from(secondary_path);
                let destination_metadata = self.execute_tool_operation(
                    &registry,
                    ToolOperation::InspectMetadata {
                        path: destination.clone(),
                    },
                    false,
                );
                let destination_revision = match destination_metadata.value {
                    crate::ToolValue::Metadata(metadata) => metadata.sha256,
                    _ => None,
                };
                if destination_revision != change.resulting_revision {
                    return self.undo_conflict(request);
                }
                ToolOperation::Rename {
                    from: destination,
                    to: path,
                }
            }
        };
        let undo = self.execute_tool(
            request,
            approval_id,
            operation,
            now_ms,
            ToolInvocation::ReviewRollback,
        )?;
        if matches!(
            &undo,
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    ..
                },
                ..
            }
        ) {
            let change = self
                .changes
                .set_disposition(change_id, ReviewDisposition::Rejected)?;
            self.persist_change_review(&change, now_ms)?;
        }
        Ok(undo)
    }

    fn undo_conflict(&self, request: ToolRequest) -> Result<RuntimeCommandResult, RuntimeError> {
        Ok(RuntimeCommandResult::ToolExecuted {
            task_id: request.task_id,
            action_id: request.action_id,
            result: ToolResult::failure(
                ToolOutcome::Conflict,
                "user or another actor changed the file after the agent edit",
            ),
        })
    }

    fn persist_change_review(
        &self,
        change: &ChangeRecord,
        now_ms: u64,
    ) -> Result<(), RuntimeError> {
        if let Some(store) = &self.store {
            store.save_change(StoreChangeRecord {
                change_id: change.id,
                session_id: change.session_id,
                turn_id: change.turn_id,
                task_id: change.task_id.0,
                attempt_id: change.attempt_id.sequence,
                action_id: change.action_id.as_str().to_owned(),
                kind: format!("{:?}", change.kind),
                origin: format!("{:?}", change.origin),
                disposition: format!("{:?}", change.disposition),
                path: change.path.clone(),
                secondary_path: change.secondary_path.clone(),
                original_content: change.original_content.clone(),
                original_revision: change.original_revision.clone(),
                resulting_revision: change.resulting_revision.clone(),
                updated_at_ms: now_ms,
            })?;
        }
        Ok(())
    }

    fn persist_request_lifecycle(
        &mut self,
        request_id: RequestId,
        lifecycle: RequestLifecycle,
        partial_response: String,
        observed_at_ms: u64,
    ) -> Result<(), RuntimeError> {
        let sequence = self
            .request_lifecycle_sequences
            .entry(request_id)
            .or_insert(0);
        let current_sequence = *sequence;
        *sequence = sequence.saturating_add(1);
        if let Some(store) = &self.store {
            store.save_request_lifecycle(RequestLifecycleRecord {
                request_id: request_id.0,
                sequence: current_sequence,
                lifecycle: format!("{lifecycle:?}"),
                partial_response: partial_response.clone(),
                observed_at_ms,
            })?;
            store.update_request_lifecycle(
                request_id.0,
                format!("{lifecycle:?}"),
                partial_response,
                observed_at_ms,
            )?;
            if let (Some((attempt_id, _)), Some(model)) = (
                self.request_attempts.get(&request_id),
                self.request_models.get(&request_id),
            ) {
                let terminal = lifecycle.is_terminal();
                store.save_quota_reservation(orbit_store::QuotaReservationRecord {
                    attempt_id: *attempt_id,
                    request_id: request_id.0,
                    provider: model.provider.as_str().to_owned(),
                    model: model.model.as_str().to_owned(),
                    state: if terminal { "Released" } else { "Reserved" }.to_owned(),
                    unresolved: !terminal,
                    updated_at_ms: observed_at_ms,
                })?;
            }
        }
        Ok(())
    }

    fn accept_stream_event(
        &mut self,
        event: StreamEvent,
    ) -> Result<RuntimeCommandResult, RuntimeError> {
        let request_id = event.request_id;
        let event_id = event.event_id;
        let observed_at_ms = event.observed_at_ms;
        let task_id = self.request_tasks.get(&request_id).copied();
        let bytes = match &event.kind {
            StreamEventKind::Chunk(bytes) => Some(bytes.len()),
            _ => None,
        };
        let text = match &event.kind {
            StreamEventKind::Chunk(chunk) => String::from_utf8(chunk.clone()).ok(),
            _ => None,
        };
        let text_for_persistence = text.clone();
        let event_kind = event.kind.clone();
        let acceptance = self.gateway.accept_event(event)?;
        let applied = matches!(&acceptance, EventAcceptance::Applied(_));
        let lifecycle = acceptance.lifecycle();
        if let Some(lifecycle) = lifecycle {
            self.request_lifecycles.insert(request_id, lifecycle);
            self.emit(RuntimeEvent::RequestLifecycle {
                request_id,
                lifecycle,
            });
        }
        if applied && let Some(bytes) = bytes {
            self.emit(RuntimeEvent::StreamDelta { request_id, bytes });
        }
        if applied && let Some(text) = text {
            self.emit(RuntimeEvent::StreamText { request_id, text });
        }
        if let Some(task_id) = task_id {
            if applied {
                if let Some((session_id, turn_id)) = self.request_turns.get(&request_id).copied() {
                    if let Some(text) = text_for_persistence {
                        if let Some(session) = self.sessions.get_mut(&session_id) {
                            session
                                .responses
                                .entry(turn_id)
                                .or_default()
                                .push_str(&text);
                        }
                    }
                    if lifecycle.is_some_and(RequestLifecycle::is_terminal)
                        || self
                            .request_lifecycles
                            .get(&request_id)
                            .is_some_and(|state| *state == RequestLifecycle::Streaming)
                    {
                        if let (Some(store), Some(session)) =
                            (&self.store, self.sessions.get(&session_id))
                        {
                            store.save_turn(TurnRecord {
                                session_id: session_id.0,
                                turn_id: turn_id.0,
                                prompt: session.turns.get(&turn_id).cloned().ok_or(
                                    RuntimeError::InvalidState("turn missing for request"),
                                )?,
                                response: session
                                    .responses
                                    .get(&turn_id)
                                    .cloned()
                                    .unwrap_or_default(),
                                state: lifecycle
                                    .map(|state| format!("{state:?}"))
                                    .unwrap_or_else(|| "Streaming".to_owned()),
                                created_at_ms: observed_at_ms,
                                updated_at_ms: observed_at_ms,
                            })?;
                        }
                    }
                }
                if matches!(event_kind, StreamEventKind::OutcomeUnknown) {
                    if let Some(store) = &self.store {
                        if let Some((attempt_id, _)) = self.request_attempts.get(&request_id) {
                            store.save_recovery(orbit_store::RecoveryRecord {
                                task_id: task_id.0,
                                attempt_id: *attempt_id,
                                state: "OutcomeUnknown".to_owned(),
                                evidence_json: format!("{{\"request_id\":{}}}", request_id.0),
                                updated_at_ms: observed_at_ms,
                            })?;
                        }
                    }
                }
            }
            if let Some(lifecycle) = lifecycle {
                let partial_response = self
                    .request_turns
                    .get(&request_id)
                    .and_then(|(session_id, turn_id)| {
                        self.sessions
                            .get(session_id)
                            .map(|session| (session, turn_id))
                    })
                    .and_then(|(session, turn_id)| session.responses.get(turn_id))
                    .cloned()
                    .unwrap_or_default();
                self.persist_request_lifecycle(
                    request_id,
                    lifecycle,
                    partial_response,
                    observed_at_ms,
                )?;
                if let Some((attempt_id, _)) = self.request_attempts.get(&request_id).copied() {
                    let recovery_safety = if lifecycle == RequestLifecycle::Completed {
                        RecoverySafetyState::ReadyToResume
                    } else if lifecycle.is_terminal() {
                        RecoverySafetyState::Prepared
                    } else {
                        RecoverySafetyState::RequiresReconciliation
                    };
                    let sequence = self
                        .request_lifecycle_sequences
                        .get(&request_id)
                        .copied()
                        .unwrap_or(1);
                    self.persist_typed_checkpoint(
                        task_id,
                        orbit_tasks::ExecutionAttemptId {
                            task_id,
                            sequence: attempt_id,
                        },
                        Some(request_id),
                        sequence,
                        recovery_safety,
                        observed_at_ms,
                    )?;
                }
                if let Some(store) = &self.store {
                    if let (Some(model), Some((attempt_id, _))) = (
                        self.request_models.get(&request_id),
                        self.request_attempts.get(&request_id),
                    ) {
                        let usage = match &event_kind {
                            StreamEventKind::Usage {
                                usage,
                                source,
                                completeness,
                            } => Some((usage, source, *completeness)),
                            StreamEventKind::Completed { usage, source, .. }
                            | StreamEventKind::Failed { usage, source } => {
                                Some((usage, source, UsageCompleteness::Final))
                            }
                            _ => None,
                        };
                        if let Some((usage, source, completeness)) = usage {
                            store.save_usage_event(UsageEventRecord {
                                event_id: event_id.0,
                                request_id: request_id.0,
                                attempt_id: *attempt_id,
                                provider: model.provider.as_str().to_owned(),
                                model: model.model.as_str().to_owned(),
                                lifecycle: format!("{lifecycle:?}"),
                                input_tokens: usage.input_tokens,
                                output_tokens: usage.output_tokens,
                                total_tokens: usage.total_tokens,
                                source: format!("{source:?}"),
                                completeness: format!("{completeness:?}"),
                                observed_at_ms,
                            })?;
                        }
                    }
                }
            }
            if lifecycle.is_some_and(RequestLifecycle::is_terminal) {
                if let Some(session_id) = self.task_sessions.get(&task_id).copied() {
                    if let Some(session) = self.sessions.get_mut(&session_id) {
                        if session.active_task == Some(task_id) {
                            session.active_task = None;
                        }
                    }
                }
                let state = if lifecycle == Some(RequestLifecycle::Completed) {
                    TaskState::Completed
                } else if lifecycle == Some(RequestLifecycle::Cancelled) {
                    TaskState::Cancelled
                } else {
                    TaskState::Failed
                };
                self.persist_task_snapshot(
                    task_id,
                    !matches!(
                        lifecycle,
                        Some(RequestLifecycle::Completed | RequestLifecycle::Cancelled)
                    ),
                    observed_at_ms,
                )?;
                self.emit(RuntimeEvent::TaskUpdated { task_id, state });
            }
        }
        Ok(RuntimeCommandResult::StreamApplied {
            acceptance,
            lifecycle,
        })
    }

    fn restore_binding(
        &mut self,
        task: TaskId,
        session: AgentSessionId,
        turn: AgentTurnId,
    ) -> Result<(), RuntimeError> {
        if self.task_sessions.get(&task) != Some(&session)
            || !self
                .sessions
                .get(&session)
                .is_some_and(|s| s.turns.contains_key(&turn))
            || self
                .task_turns
                .get(&task)
                .is_some_and(|pair| *pair != (session, turn))
        {
            return Err(StoreError::Corrupt("inconsistent task-turn identity".into()).into());
        }
        self.task_turns.insert(task, (session, turn));
        Ok(())
    }

    fn mode_for_task(&self, task_id: TaskId) -> Result<AgentMode, RuntimeError> {
        let session_id = self
            .task_sessions
            .get(&task_id)
            .copied()
            .ok_or(RuntimeError::TaskNotFound(task_id))?;
        self.sessions
            .get(&session_id)
            .map(|session| session.mode)
            .ok_or(RuntimeError::SessionNotFound(session_id))
    }

    fn record_activity(&mut self, task: TaskId, line: String) {
        if let Some(&(session, turn)) = self.task_turns.get(&task) {
            self.record_turn_activity(session, turn, line);
        }
    }

    fn record_turn_activity(&mut self, session: AgentSessionId, turn: AgentTurnId, line: String) {
        if self.activity.len() >= self.event_capacity {
            self.activity.pop_front();
        }
        self.activity.push_back((session, turn, line));
    }

    fn emit(&mut self, event: RuntimeEvent) {
        match &event {
            RuntimeEvent::RequestLifecycle {
                request_id,
                lifecycle,
            } => {
                if let Some(&(session, turn)) = self.request_turns.get(request_id) {
                    self.record_turn_activity(session, turn, format!("Request · {lifecycle:?}"));
                }
            }
            RuntimeEvent::TaskUpdated { task_id, state } => {
                self.record_activity(*task_id, format!("Task · {state:?}"))
            }
            RuntimeEvent::PermissionDecision {
                task_id,
                decision,
                reason,
            } => self.record_activity(*task_id, format!("Permission · {decision:?} · {reason:?}")),
            RuntimeEvent::ToolCompleted {
                task_id, outcome, ..
            } => self.record_activity(*task_id, format!("Tool · {outcome:?}")),
            _ => {}
        }
        if self.events.len() >= self.event_capacity {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
}

impl Drop for AgentSessionDriver {
    fn drop(&mut self) {
        if let (Some(store), Some(owner_id)) = (&self.store, &self.ownership_id) {
            let _ = store.release_ownership_generation(owner_id, self.ownership_generation, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checkpoint::{ActionId, ExecutionAttemptId};
    use crate::gateway::{ProviderError, ProviderRequest};
    use crate::tool_permissions::{PermissionReason, ToolKind, ToolRequest};
    use crate::tools::{CommandSpec, ToolValue};
    use orbit_models::{
        AccessState, AttemptId, Availability, Capability, CostClassification, EvidenceFreshness,
        ModelKey, ProviderTerms,
    };
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn digest(bytes: &[u8]) -> String {
        format!("{:x}", Sha256::digest(bytes))
    }

    struct TestProvider {
        id: orbit_models::ProviderId,
        requests: Arc<std::sync::Mutex<Vec<ProviderRequest>>>,
        result: Result<(), ProviderError>,
    }

    impl ProviderAdapter for TestProvider {
        fn provider(&self) -> orbit_models::ProviderId {
            self.id
        }

        fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
            self.requests.lock().unwrap().push(request.clone());
            self.result.clone()
        }

        fn cancel(&mut self, _attempt: AttemptId) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    struct StoreObservingProvider {
        store: Arc<OrbitStore>,
        observed_authorization: Arc<AtomicBool>,
    }

    impl ProviderAdapter for StoreObservingProvider {
        fn provider(&self) -> orbit_models::ProviderId {
            orbit_models::ProviderId::Groq
        }

        fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
            let authorized = self
                .store
                .requests()
                .map(|requests| {
                    requests.iter().any(|record| {
                        record.request_id == request.request_id.0
                            && record.lifecycle == "DispatchBoundaryEntered"
                            && record.dispatch_authorized
                    })
                })
                .unwrap_or(false);
            self.observed_authorization
                .store(authorized, Ordering::SeqCst);
            Ok(())
        }

        fn cancel(&mut self, _attempt: AttemptId) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    struct TestNativeBufferCoordinator {
        registry: ToolRegistry,
    }

    impl NativeBufferCoordinator for TestNativeBufferCoordinator {
        fn execute(&self, operation: ToolOperation) -> ToolResult {
            self.registry.execute(operation)
        }
    }

    fn verified_model() -> ModelRecord {
        let key = ModelKey::new(orbit_models::ProviderId::Groq, "test-model").unwrap();
        ModelRecord {
            key,
            display_name: "Test Model".to_owned(),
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
            metadata_provenance: "synthetic-test".to_owned(),
        }
    }

    fn runtime_with_provider(
        provider_result: Result<(), ProviderError>,
    ) -> (AgentSessionDriver, AgentSessionId) {
        recording_runtime(provider_result, Default::default())
    }

    fn recording_runtime(
        provider_result: Result<(), ProviderError>,
        requests: Arc<std::sync::Mutex<Vec<ProviderRequest>>>,
    ) -> (AgentSessionDriver, AgentSessionId) {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        runtime.register_model(verified_model()).unwrap();
        runtime
            .register_provider(Box::new(TestProvider {
                id: orbit_models::ProviderId::Groq,
                requests,
                result: provider_result,
            }))
            .unwrap();
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "hello".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        (runtime, session_id)
    }

    #[test]
    fn queued_dispatch_uses_originating_turn() {
        let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
        let (mut runtime, session_id) = recording_runtime(Ok(()), requests.clone());
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "later prompt".into(),
                now_ms: 2,
            })
            .unwrap();
        let RuntimeCommandResult::TaskStarted { request, .. } = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8192,
                reserved_output: 1024,
                safety_margin: 256,
                now_ms: 3,
            })
            .unwrap()
        else {
            panic!("expected dispatch")
        };
        assert_eq!(requests.lock().unwrap()[0].payload, b"hello");
        let model = runtime.read_model();
        let turns = &model.sessions[0].turns;
        assert_eq!(turns[0].activity.last().unwrap(), "Request · Started");
        assert_eq!(turns[1].activity, ["Agent · queued"]);
        assert_eq!(
            runtime.request_turns[&request.request_id],
            (session_id, runtime.read_model().sessions[0].turns[0].id)
        );
    }

    #[test]
    fn ask_mode_does_not_create_a_task() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        let created = runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Ask,
            })
            .unwrap();
        let session_id = match created {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        let result = runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "read this".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        assert!(matches!(
            result,
            RuntimeCommandResult::PromptAccepted { task_id: None, .. }
        ));
    }

    #[test]
    fn plan_mode_rejects_task_start() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Plan,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "prepare a plan".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        let error = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 2,
            })
            .unwrap_err();
        assert!(matches!(error, RuntimeError::ModeDenied(AgentMode::Plan)));
    }

    #[test]
    fn synthetic_provider_completes_stream_and_releases_slot() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        runtime.register_model(verified_model()).unwrap();
        runtime
            .register_provider(Box::new(TestProvider {
                id: orbit_models::ProviderId::Groq,
                requests: Default::default(),
                result: Ok(()),
            }))
            .unwrap();
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "hello".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        let started = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 2,
            })
            .unwrap();
        let (request, attempt) = match started {
            RuntimeCommandResult::TaskStarted {
                request, attempt, ..
            } => (request, attempt),
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::AcceptStreamEvent {
                event: StreamEvent {
                    event_id: orbit_models::EventId(1),
                    request_id: request.request_id,
                    attempt_id: request.attempt_id,
                    network_attempt: request.network_attempt,
                    kind: StreamEventKind::Completed {
                        usage: orbit_models::TokenUsage {
                            input_tokens: Some(1),
                            output_tokens: Some(1),
                            total_tokens: Some(2),
                            ..Default::default()
                        },
                        source: orbit_models::TokenSource::Reported,
                        timing: None,
                    },
                    observed_at_ms: 3,
                },
            })
            .unwrap();
        assert!(runtime.gateway.coordinator().active_binding().is_none());
        assert_eq!(attempt.task_id, TaskId(0));
        assert!(attempt.sequence > 0);
    }

    #[test]
    fn durable_request_lifecycle_and_usage_survive_restart() {
        let path = std::env::temp_dir().join(format!(
            "orbit-runtime-lifecycle-{}-{}.sqlite",
            std::process::id(),
            1_u128
        ));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
        {
            let store = Arc::new(OrbitStore::open(&path).unwrap());
            let observed_authorization = Arc::new(AtomicBool::new(false));
            let mut runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
            runtime.register_model(verified_model()).unwrap();
            runtime
                .register_provider(Box::new(StoreObservingProvider {
                    store: store.clone(),
                    observed_authorization: observed_authorization.clone(),
                }))
                .unwrap();
            let session_id = match runtime
                .execute(RuntimeCommand::CreateSession {
                    mode: AgentMode::Agent,
                })
                .unwrap()
            {
                RuntimeCommandResult::SessionCreated { session_id } => session_id,
                _ => panic!("unexpected result"),
            };
            runtime
                .execute(RuntimeCommand::SubmitPrompt {
                    session_id: Some(session_id),
                    prompt: "durable request".to_owned(),
                    now_ms: 1,
                })
                .unwrap();
            let request = match runtime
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
            assert!(observed_authorization.load(Ordering::SeqCst));
            runtime
                .execute(RuntimeCommand::AcceptStreamEvent {
                    event: StreamEvent {
                        event_id: orbit_models::EventId(77),
                        request_id: request.request_id,
                        attempt_id: request.attempt_id,
                        network_attempt: request.network_attempt,
                        kind: StreamEventKind::Completed {
                            usage: orbit_models::TokenUsage {
                                input_tokens: Some(2),
                                output_tokens: Some(3),
                                total_tokens: Some(5),
                                ..Default::default()
                            },
                            source: orbit_models::TokenSource::Reported,
                            timing: None,
                        },
                        observed_at_ms: 3,
                    },
                })
                .unwrap();
            drop(runtime);
            Arc::try_unwrap(store).unwrap().close().unwrap();
        }
        let store = Arc::new(OrbitStore::open(&path).unwrap());
        let requests = store.requests().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].lifecycle, "Completed");
        drop(store);
        let restored_store = Arc::new(OrbitStore::open(&path).unwrap());
        let restored_runtime =
            AgentSessionDriver::new_default_with_store(restored_store.clone()).unwrap();
        assert!(restored_runtime.read_model().checkpoint_entries >= 1);
        drop(restored_runtime);
        Arc::try_unwrap(restored_store).unwrap().close().unwrap();
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn invalid_typed_checkpoint_fails_closed_on_restore() {
        let path = std::env::temp_dir().join(format!(
            "orbit-runtime-invalid-checkpoint-{}-{}.sqlite",
            std::process::id(),
            1_u128
        ));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
        let store = OrbitStore::open(&path).unwrap();
        store
            .save_checkpoint(orbit_store::CheckpointRecord {
                checkpoint_id: "invalid-checkpoint".to_owned(),
                task_id: 1,
                attempt_id: 1,
                session_ref: "orbit-session-1".to_owned(),
                sequence: 1,
                payload_json: "{\"format_version\":99}".to_owned(),
                recovery_state: "Prepared".to_owned(),
                updated_at_ms: 1,
            })
            .unwrap();
        let result = AgentSessionDriver::new_default_with_store(Arc::new(store));
        assert!(matches!(
            result,
            Err(RuntimeError::Store(StoreError::Corrupt(_)))
        ));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn provider_rejection_fails_the_task_without_leaking_the_slot() {
        let (mut runtime, _) = runtime_with_provider(Err(ProviderError::Rejected));
        let error = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 2,
            })
            .unwrap_err();
        assert!(matches!(
            error,
            RuntimeError::Gateway(GatewayError::Provider(ProviderError::Rejected))
        ));
        let read_model = runtime.read_model();
        assert!(read_model.task_queue.active_task.is_none());
        assert_eq!(
            read_model.task_queue.counts.get(&TaskState::Failed),
            Some(&1)
        );
    }

    #[test]
    fn context_overflow_fails_the_task_and_preserves_the_boundary() {
        let (mut runtime, _) = runtime_with_provider(Ok(()));
        let error = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 1,
                reserved_output: 1,
                safety_margin: 0,
                now_ms: 2,
            })
            .unwrap_err();
        assert!(matches!(error, RuntimeError::Context(_)));
        let read_model = runtime.read_model();
        assert!(read_model.task_queue.active_task.is_none());
        assert_eq!(
            read_model.task_queue.counts.get(&TaskState::Failed),
            Some(&1)
        );
    }

    #[test]
    fn permission_mode_and_approval_boundaries_are_enforced() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        let plan_session = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Plan,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(plan_session),
                prompt: "plan".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        let plan_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("plan-action").unwrap(),
            "workspace",
            ToolKind::Write,
            "file.txt",
        )
        .unwrap();
        let plan_result = runtime
            .execute(RuntimeCommand::ApproveAction {
                request: plan_request,
                approval_id: ApprovalId::new("plan-approval").unwrap(),
                expires_at_ms: 100,
                now_ms: 2,
            })
            .unwrap();
        assert!(matches!(
            plan_result,
            RuntimeCommandResult::PermissionChecked {
                decision: PermissionDecision::Deny,
                reason: PermissionReason::LocalFirstPolicy,
            }
        ));

        let agent_session = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(agent_session),
                prompt: "agent".to_owned(),
                now_ms: 3,
            })
            .unwrap();
        let agent_request = ToolRequest::new(
            TaskId(1),
            ExecutionAttemptId {
                task_id: TaskId(1),
                sequence: 1,
            },
            ActionId::new("agent-action").unwrap(),
            "workspace",
            ToolKind::Read,
            "file.txt",
        )
        .unwrap();
        let agent_result = runtime
            .execute(RuntimeCommand::ApproveAction {
                request: agent_request,
                approval_id: ApprovalId::new("agent-approval").unwrap(),
                expires_at_ms: 100,
                now_ms: 4,
            })
            .unwrap();
        assert!(matches!(
            agent_result,
            RuntimeCommandResult::PermissionChecked {
                decision: PermissionDecision::Allow,
                reason: PermissionReason::ExplicitApproval,
            }
        ));
    }

    #[test]
    fn duplicate_and_stale_stream_events_are_rejected_safely() {
        let (mut runtime, _) = runtime_with_provider(Ok(()));
        let request = match runtime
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
        let event = StreamEvent {
            event_id: orbit_models::EventId(10),
            request_id: request.request_id,
            attempt_id: request.attempt_id,
            network_attempt: request.network_attempt,
            kind: StreamEventKind::Chunk(vec![1]),
            observed_at_ms: 3,
        };
        let first = runtime
            .execute(RuntimeCommand::AcceptStreamEvent {
                event: event.clone(),
            })
            .unwrap();
        assert!(matches!(
            first,
            RuntimeCommandResult::StreamApplied {
                acceptance: EventAcceptance::Applied(RequestLifecycle::Streaming),
                ..
            }
        ));
        let duplicate = runtime
            .execute(RuntimeCommand::AcceptStreamEvent { event })
            .unwrap();
        assert!(matches!(
            duplicate,
            RuntimeCommandResult::StreamApplied {
                acceptance: EventAcceptance::Duplicate,
                lifecycle: None,
            }
        ));
        let stale = runtime.execute(RuntimeCommand::AcceptStreamEvent {
            event: StreamEvent {
                event_id: orbit_models::EventId(11),
                request_id: request.request_id,
                attempt_id: orbit_models::AttemptId(999),
                network_attempt: request.network_attempt,
                kind: StreamEventKind::Chunk(vec![2]),
                observed_at_ms: 4,
            },
        });
        assert!(matches!(
            stale,
            Err(RuntimeError::Gateway(GatewayError::StaleEvent))
        ));
    }

    #[test]
    fn sessions_keep_distinct_turns_and_tasks() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        let first = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(first),
                prompt: "first".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        let second = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Queue,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(second),
                prompt: "second".to_owned(),
                now_ms: 2,
            })
            .unwrap();
        let model = verified_model();
        let preference = RuntimeCommand::PreferModel {
            session_id: first,
            model: Some(model.key.clone()),
        };
        let _ = runtime.drain_events(usize::MAX);
        assert!(runtime.execute(preference).is_err());
        assert!(runtime.drain_events(usize::MAX).is_empty());
        runtime.register_model(model.clone()).unwrap();
        runtime
            .execute(RuntimeCommand::PreferModel {
                session_id: first,
                model: Some(model.key.clone()),
            })
            .unwrap();
        assert_eq!(
            runtime.drain_events(usize::MAX),
            [RuntimeEvent::SessionUpdated {
                session_id: first,
                mode: AgentMode::Agent,
            }]
        );
        let read_model = runtime.read_model();
        assert_eq!(read_model.sessions.len(), 2);
        assert_eq!(read_model.sessions[0].preferred_model, Some(model.key));
        assert_eq!(read_model.sessions[1].preferred_model, None);
        assert_eq!(read_model.task_queue.tasks.len(), 2);
        assert_eq!(read_model.sessions[0].turn_count, 1);
        assert_eq!(read_model.sessions[1].turn_count, 1);
        assert_eq!(read_model.sessions[0].turns[0].prompt, "first");
        assert_eq!(read_model.sessions[1].turns[0].prompt, "second");
        assert_ne!(
            read_model.sessions[0].active_task,
            read_model.sessions[1].active_task
        );
    }

    #[test]
    fn persisted_runtime_restores_sessions_turns_and_safe_tasks() {
        let model = verified_model();
        let file = ContextItem::new(
            "file:1:src/lib.rs",
            ContextPayload::FileReference(FileReference::new("src/lib.rs", None).unwrap()),
            ContextRequirement::Required,
            90,
            90,
            TokenCount::Estimated(10),
            ContextProvenance::new("worktree:1", None).unwrap(),
        )
        .unwrap();
        let path = std::env::temp_dir().join(format!(
            "orbit-runtime-store-{}-{}.sqlite",
            std::process::id(),
            1_u128
        ));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
        {
            let store = Arc::new(OrbitStore::open(&path).unwrap());
            let mut runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
            let session_id = match runtime
                .execute(RuntimeCommand::CreateSession {
                    mode: AgentMode::Agent,
                })
                .unwrap()
            {
                RuntimeCommandResult::SessionCreated { session_id } => session_id,
                _ => panic!("unexpected result"),
            };
            runtime.register_model(model.clone()).unwrap();
            runtime
                .execute(RuntimeCommand::PreferModel {
                    session_id,
                    model: Some(model.key.clone()),
                })
                .unwrap();
            runtime.attach_context(session_id, file.clone()).unwrap();
            runtime.set_mode(session_id, AgentMode::Agent).unwrap();
            runtime
                .execute(RuntimeCommand::SubmitPrompt {
                    session_id: Some(session_id),
                    prompt: "durable prompt".to_owned(),
                    now_ms: 7,
                })
                .unwrap();
            drop(runtime);
            Arc::try_unwrap(store).unwrap().close().unwrap();
        }
        {
            let store = Arc::new(OrbitStore::open(&path).unwrap());
            let mut runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
            let read_model = runtime.read_model();
            assert_eq!(read_model.sessions.len(), 1);
            assert_eq!(read_model.sessions[0].turn_count, 1);
            let session = &read_model.sessions[0];
            assert_eq!(
                runtime.task_turns.get(&TaskId(0)),
                Some(&(session.id, session.turns[0].id))
            );
            assert_eq!(session.preferred_model, Some(model.key));
            assert_eq!(
                session.files,
                vec![(file.id.clone(), "src/lib.rs".to_owned())]
            );
            let session_id = read_model.selected_session.unwrap();
            runtime.remove_context(session_id, file.id).unwrap();
            let _ = runtime.drain_events(usize::MAX);
            runtime
                .execute(RuntimeCommand::PreferModel {
                    session_id,
                    model: None,
                })
                .unwrap();
            assert_eq!(
                runtime.drain_events(usize::MAX),
                [RuntimeEvent::SessionUpdated {
                    session_id,
                    mode: AgentMode::Agent,
                }]
            );
            assert_eq!(store.session_files(session_id.0).unwrap(), "[]");
            assert_eq!(store.sessions().unwrap()[0].selected_model, None);
            assert_eq!(read_model.task_queue.tasks.len(), 1);
            drop(runtime);
            Arc::try_unwrap(store).unwrap().close().unwrap();
        }
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn isolated_mcp_durable_approval_cancel_and_restart() {
        use crate::skills_mcp::{McpCallOutcome, McpTransport, SkillTrust};
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("orbit-local-{}-{stamp}.sqlite", std::process::id()));
        for pass in 0..2 {
            let store = Arc::new(OrbitStore::open(&path).unwrap());
            let mut runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
            assert_eq!(runtime.read_model().journal_entries, pass * 2);
            let id = "local".to_owned();
            runtime
                .execute(RuntimeCommand::RegisterMcpServer {
                    config: McpServerConfig {
                        id: id.clone(),
                        transport: McpTransport::IsolatedLocal,
                        enabled: true,
                        trust: SkillTrust::UntrustedFilesystem,
                    },
                })
                .unwrap();
            runtime
                .execute(RuntimeCommand::ConnectMcpServer {
                    id: id.clone(),
                    explicit_approval: true,
                })
                .unwrap();
            let call = |explicit_approval, cancelled| RuntimeCommand::CallLocalMcp {
                id: id.clone(),
                text: "synthetic".into(),
                explicit_approval,
                cancelled,
                now_ms: 1,
            };
            assert!(runtime.execute(call(false, false)).is_err());
            for cancelled in [true, false] {
                let RuntimeCommandResult::LocalMcpFinished { outcome, .. } =
                    runtime.execute(call(true, cancelled)).unwrap()
                else {
                    panic!()
                };
                assert_eq!(
                    outcome,
                    if cancelled {
                        McpCallOutcome::Cancelled
                    } else {
                        McpCallOutcome::Success("synthetic".into())
                    }
                );
            }
            let records = store.journals().unwrap();
            assert_eq!(records.len(), (pass + 1) * 2);
            for status in ["Cancelled", "ConfirmedSuccess"] {
                assert_eq!(
                    records
                        .iter()
                        .filter(|entry| entry.status == status && entry.durable_intent)
                        .count(),
                    pass + 1
                );
            }
            drop(runtime);
            Arc::try_unwrap(store).unwrap().close().unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn authorized_tool_executes_only_after_permission_and_durable_intent() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("orbit-tool-runtime-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let db_path = root.join("orbit.sqlite");
        let store = Arc::new(OrbitStore::open(&db_path).unwrap());
        let executable = std::env::current_exe().unwrap();
        let workspace = WorkspaceBoundary::new(&root)
            .unwrap()
            .with_executable_root(executable.parent().unwrap())
            .unwrap();
        let workspace_name = workspace.root().display().to_string();
        let mut runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
        runtime.set_tool_workspace(workspace);
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "write a fixture".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "another turn".to_owned(),
                now_ms: 2,
            })
            .unwrap();
        runtime
            .execute(RuntimeCommand::GrantPermission {
                permission: ToolPermission {
                    workspace: workspace_name.clone(),
                    task_id: TaskId(0),
                    kinds: BTreeSet::from([ToolKind::Write, ToolKind::Delete, ToolKind::Terminal]),
                    approval_required: BTreeSet::new(),
                },
            })
            .unwrap();
        let blocked_operation = ToolOperation::CreateFile {
            path: root.join("blocked.txt"),
            contents: "blocked".to_owned(),
        };
        let blocked_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("blocked-action").unwrap(),
            workspace_name.clone(),
            ToolKind::Write,
            blocked_operation.target(),
        )
        .unwrap();
        assert!(matches!(
            runtime
                .execute(RuntimeCommand::ExecuteTool {
                    request: blocked_request,
                    approval_id: None,
                    operation: blocked_operation,
                    now_ms: 3,
                })
                .unwrap(),
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Unavailable,
                    ..
                },
                ..
            }
        ));
        assert!(!root.join("blocked.txt").exists());
        let command_operation = ToolOperation::ExecuteCommand(CommandSpec {
            executable,
            args: vec!["--help".to_owned()],
            cwd: root.clone(),
            env: BTreeMap::new(),
            timeout_ms: 30_000,
        });
        let command_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("command-action").unwrap(),
            workspace_name.clone(),
            ToolKind::Terminal,
            command_operation.target(),
        )
        .unwrap();
        assert!(matches!(
            runtime
                .execute(RuntimeCommand::ExecuteUserCommand {
                    request: command_request,
                    approval_id: None,
                    operation: command_operation,
                    now_ms: 3,
                })
                .unwrap(),
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    value: ToolValue::Command(_),
                    ..
                },
                ..
            }
        ));
        runtime.native_buffer_coordinator = Some(Arc::new(TestNativeBufferCoordinator {
            registry: runtime.tools.clone().unwrap(),
        }));
        let operation = ToolOperation::CreateFile {
            path: root.join("fixture.txt"),
            contents: "controlled".to_owned(),
        };
        let request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("tool-action").unwrap(),
            workspace_name.clone(),
            ToolKind::Write,
            operation.target(),
        )
        .unwrap();
        let result = runtime
            .execute(RuntimeCommand::ExecuteTool {
                request,
                approval_id: None,
                operation,
                now_ms: 3,
            })
            .unwrap();
        assert!(matches!(
            result,
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    ..
                },
                ..
            }
        ));
        assert!(root.join("fixture.txt").is_file());
        assert_eq!(runtime.read_model().journal_entries, 2);
        let changes = match runtime.execute(RuntimeCommand::InspectChanges).unwrap() {
            RuntimeCommandResult::Changes { changes } => changes,
            _ => panic!("unexpected result"),
        };
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].kind, ChangeKind::Added);
        assert_eq!(changes[0].turn_id, 0);
        let added_change_id = changes[0].id;
        let edit_operation = ToolOperation::EditFile {
            path: root.join("fixture.txt"),
            expected_sha256: digest(b"controlled"),
            replacement: "changed".to_owned(),
        };
        let edit_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("edit-action").unwrap(),
            workspace_name.clone(),
            ToolKind::Write,
            edit_operation.target(),
        )
        .unwrap();
        assert!(matches!(
            runtime
                .execute(RuntimeCommand::ExecuteTool {
                    request: edit_request,
                    approval_id: None,
                    operation: edit_operation,
                    now_ms: 3,
                })
                .unwrap(),
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    ..
                },
                ..
            }
        ));
        let changes = match runtime.execute(RuntimeCommand::InspectChanges).unwrap() {
            RuntimeCommandResult::Changes { changes } => changes,
            _ => panic!("unexpected result"),
        };
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[1].kind, ChangeKind::Modified);
        assert_eq!(changes[1].original_content.as_deref(), Some("controlled"));
        let undo_edit_operation = ToolOperation::EditFile {
            path: root.join("fixture.txt"),
            expected_sha256: digest(b"changed"),
            replacement: "controlled".to_owned(),
        };
        let undo_edit_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("undo-edit-action").unwrap(),
            workspace_name.clone(),
            ToolKind::Write,
            undo_edit_operation.target(),
        )
        .unwrap();
        std::fs::write(root.join("fixture.txt"), "external").unwrap();
        assert!(matches!(
            runtime
                .execute(RuntimeCommand::UndoChange {
                    change_id: changes[1].id,
                    request: undo_edit_request.clone(),
                    approval_id: None,
                    now_ms: 4,
                })
                .unwrap(),
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Conflict,
                    ..
                },
                ..
            }
        ));
        std::fs::write(root.join("fixture.txt"), "changed").unwrap();
        assert!(matches!(
            runtime
                .execute(RuntimeCommand::UndoChange {
                    change_id: changes[1].id,
                    request: undo_edit_request,
                    approval_id: None,
                    now_ms: 4,
                })
                .unwrap(),
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    ..
                },
                ..
            }
        ));
        assert_eq!(
            std::fs::read_to_string(root.join("fixture.txt")).unwrap(),
            "controlled"
        );
        let restored_store = Arc::new(OrbitStore::open(&db_path).unwrap());
        let restored_runtime =
            AgentSessionDriver::new_default_with_store(restored_store.clone()).unwrap();
        assert_eq!(restored_runtime.read_model().journal_entries, 4);
        assert_eq!(restored_runtime.read_model().changes.len(), 3);
        let restored = restored_runtime.read_model();
        assert_eq!(restored.changes[2].origin, ChangeOrigin::User);
        assert_eq!(restored.changes[2].disposition, ReviewDisposition::Accepted);
        drop(restored_runtime);
        Arc::try_unwrap(restored_store).unwrap().close().unwrap();
        let undo_operation = ToolOperation::Delete {
            path: root.join("fixture.txt"),
        };
        let undo_request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("undo-action").unwrap(),
            workspace_name,
            ToolKind::Delete,
            undo_operation.target(),
        )
        .unwrap();
        let undo = runtime
            .execute(RuntimeCommand::UndoChange {
                change_id: added_change_id,
                request: undo_request,
                approval_id: None,
                now_ms: 5,
            })
            .unwrap();
        assert!(matches!(
            undo,
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Success,
                    ..
                },
                ..
            }
        ));
        assert!(!root.join("fixture.txt").exists());
        let changes = match runtime.execute(RuntimeCommand::InspectChanges).unwrap() {
            RuntimeCommandResult::Changes { changes } => changes,
            _ => panic!("unexpected result"),
        };
        assert_eq!(changes.len(), 4);
        assert_eq!(changes[3].origin, ChangeOrigin::User);
        assert_eq!(changes[3].disposition, ReviewDisposition::Accepted);
        assert_eq!(changes[0].disposition, ReviewDisposition::Rejected);
        drop(runtime);
        Arc::try_unwrap(store).unwrap().close().unwrap();
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn mutating_tool_requires_durable_store_before_side_effect() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "orbit-tool-without-store-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let workspace = WorkspaceBoundary::new(&root).unwrap();
        let workspace_name = workspace.root().display().to_string();
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        runtime.set_tool_workspace(workspace);
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Agent,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::SubmitPrompt {
                session_id: Some(session_id),
                prompt: "write without store".to_owned(),
                now_ms: 1,
            })
            .unwrap();
        runtime
            .execute(RuntimeCommand::GrantPermission {
                permission: ToolPermission {
                    workspace: workspace_name.clone(),
                    task_id: TaskId(0),
                    kinds: BTreeSet::from([ToolKind::Write]),
                    approval_required: BTreeSet::new(),
                },
            })
            .unwrap();
        let operation = ToolOperation::CreateFile {
            path: root.join("must-not-exist.txt"),
            contents: "blocked".to_owned(),
        };
        let request = ToolRequest::new(
            TaskId(0),
            ExecutionAttemptId {
                task_id: TaskId(0),
                sequence: 1,
            },
            ActionId::new("without-store-action").unwrap(),
            workspace_name,
            ToolKind::Write,
            operation.target(),
        )
        .unwrap();
        let result = runtime
            .execute(RuntimeCommand::ExecuteTool {
                request,
                approval_id: None,
                operation,
                now_ms: 2,
            })
            .unwrap();
        assert!(matches!(
            result,
            RuntimeCommandResult::ToolExecuted {
                result: ToolResult {
                    outcome: ToolOutcome::Unavailable,
                    ..
                },
                ..
            }
        ));
        assert!(!root.join("must-not-exist.txt").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn process_interruption_fixture_child() {
        if std::env::var_os("ORBIT_CRASH_FIXTURE").is_none() {
            return;
        }
        let database = PathBuf::from(std::env::var_os("ORBIT_CRASH_DB").unwrap());
        let side_effect = PathBuf::from(std::env::var_os("ORBIT_CRASH_FILE").unwrap());
        let store = OrbitStore::open(&database).unwrap();
        store
            .save_session(SessionRecord {
                session_id: 1,
                mode: "Agent".to_owned(),
                selected_model: None,
                summary: None,
                created_at_ms: 1,
                updated_at_ms: 1,
            })
            .unwrap();
        store
            .save_task(TaskRecord {
                task_id: 1,
                session_id: Some(1),
                project_id: "0".to_owned(),
                title: "crash fixture".to_owned(),
                instructions: "preserve unresolved outcome".to_owned(),
                state: "Running".to_owned(),
                queue_order: 1,
                dependencies: Vec::new(),
                unresolved_outcome: true,
                created_at_ms: 1,
                updated_at_ms: 1,
            })
            .unwrap();
        store
            .save_journal(orbit_store::JournalRecord {
                task_id: 1,
                attempt_id: 1,
                action_id: "crash-action".to_owned(),
                status: "Started".to_owned(),
                durable_intent: true,
                effect: "FileMutation".to_owned(),
                updated_at_ms: 1,
            })
            .unwrap();
        std::fs::write(side_effect, "side effect before interruption").unwrap();
        std::process::exit(17);
    }

    #[test]
    fn process_interruption_after_side_effect_preserves_unresolved_journal() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "orbit-crash-fixture-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let database = root.join("orbit.sqlite");
        let side_effect = root.join("side-effect.txt");
        let status = smol::block_on(async {
            smol::process::Command::new(std::env::current_exe().unwrap())
                .arg("--exact")
                .arg("runtime::tests::process_interruption_fixture_child")
                .arg("--nocapture")
                .env("ORBIT_CRASH_FIXTURE", "1")
                .env("ORBIT_CRASH_DB", &database)
                .env("ORBIT_CRASH_FILE", &side_effect)
                .status()
                .await
        })
        .unwrap();
        assert_eq!(status.code(), Some(17));
        assert!(side_effect.is_file());
        let store = Arc::new(OrbitStore::open(&database).unwrap());
        let journals = store.journals().unwrap();
        assert_eq!(journals.len(), 1);
        assert_eq!(journals[0].status, "Started");
        let runtime = AgentSessionDriver::new_default_with_store(store.clone()).unwrap();
        assert_eq!(runtime.read_model().journal_entries, 1);
        assert!(runtime.read_model().task_queue.tasks.is_empty());
        drop(runtime);
        Arc::try_unwrap(store).unwrap().close().unwrap();
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn queue_mode_dispatches_tasks_sequentially() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        runtime.register_model(verified_model()).unwrap();
        runtime
            .register_provider(Box::new(TestProvider {
                id: orbit_models::ProviderId::Groq,
                requests: Default::default(),
                result: Ok(()),
            }))
            .unwrap();
        let session_id = match runtime
            .execute(RuntimeCommand::CreateSession {
                mode: AgentMode::Queue,
            })
            .unwrap()
        {
            RuntimeCommandResult::SessionCreated { session_id } => session_id,
            _ => panic!("unexpected result"),
        };
        for (prompt, now_ms) in [("first", 1), ("second", 2)] {
            runtime
                .execute(RuntimeCommand::SubmitPrompt {
                    session_id: Some(session_id),
                    prompt: prompt.to_owned(),
                    now_ms,
                })
                .unwrap();
        }
        let first_request = match runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 3,
            })
            .unwrap()
        {
            RuntimeCommandResult::TaskStarted { request, .. } => request,
            _ => panic!("unexpected result"),
        };
        runtime
            .execute(RuntimeCommand::AcceptStreamEvent {
                event: StreamEvent {
                    event_id: orbit_models::EventId(20),
                    request_id: first_request.request_id,
                    attempt_id: first_request.attempt_id,
                    network_attempt: first_request.network_attempt,
                    kind: StreamEventKind::Completed {
                        usage: Default::default(),
                        source: orbit_models::TokenSource::Estimated,
                        timing: None,
                    },
                    observed_at_ms: 4,
                },
            })
            .unwrap();
        let second_started = runtime
            .execute(RuntimeCommand::StartEligibleTask {
                context_window: 8_192,
                reserved_output: 1_024,
                safety_margin: 256,
                now_ms: 5,
            })
            .unwrap();
        assert!(matches!(
            second_started,
            RuntimeCommandResult::TaskStarted {
                task_id: TaskId(1),
                ..
            }
        ));
    }

    #[test]
    fn bounded_events_drop_oldest_without_unbounded_growth() {
        let mut runtime = AgentSessionDriver::new_default().unwrap();
        runtime.event_capacity = 2;
        runtime.emit(RuntimeEvent::Error {
            message: "one".to_owned(),
        });
        runtime.emit(RuntimeEvent::Error {
            message: "two".to_owned(),
        });
        runtime.emit(RuntimeEvent::Error {
            message: "three".to_owned(),
        });
        assert_eq!(runtime.drain_events(8).len(), 2);
    }
}
