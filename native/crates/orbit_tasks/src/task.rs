use std::collections::VecDeque;
use std::fmt;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub u64);
    };
}

id_type!(TaskId);
id_type!(ProjectId);

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SessionRef(String);

impl SessionRef {
    pub fn new(value: impl Into<String>) -> Result<Self, TaskError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(TaskError::InvalidReference);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CheckpointRef(String);

impl CheckpointRef {
    pub fn new(value: impl Into<String>) -> Result<Self, TaskError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(TaskError::InvalidReference);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ExecutionAttemptId {
    pub task_id: TaskId,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Critical,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TaskState {
    Backlog,
    Ready,
    Running,
    WaitingApproval,
    WaitingQuota,
    Paused,
    Failed,
    Completed,
    Cancelled,
}

impl TaskState {
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Failed | Self::Completed | Self::Cancelled)
    }

    pub const fn holds_active_slot(self) -> bool {
        matches!(
            self,
            Self::Running | Self::WaitingApproval | Self::WaitingQuota | Self::Paused
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WaitReason {
    Approval,
    Quota,
    CancellationPending,
    OutcomeReconciliation,
    Dependency,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureReason {
    ExecutionFailed,
    InvalidRequest,
    ProviderUnavailable,
    UserRejected,
    DependencyFailed,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReconciliationStatus {
    NotRequired,
    Pending,
    ConfirmedCompleted,
    ConfirmedFailed,
    ConfirmedCancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CancellationState {
    NotRequested,
    Requested,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttemptOutcome {
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttemptRecord {
    pub id: ExecutionAttemptId,
    pub started_at_ms: u64,
    pub finished_at_ms: Option<u64>,
    pub outcome: AttemptOutcome,
    pub failure: Option<FailureReason>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskSpec {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    pub instructions: String,
    pub priority: TaskPriority,
    pub dependencies: Vec<TaskId>,
    pub session: Option<SessionRef>,
    pub checkpoint: Option<CheckpointRef>,
}

impl TaskSpec {
    pub fn new(
        id: TaskId,
        project_id: ProjectId,
        title: impl Into<String>,
        instructions: impl Into<String>,
    ) -> Result<Self, TaskError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        Ok(Self {
            id,
            project_id,
            title,
            instructions: instructions.into(),
            priority: TaskPriority::Normal,
            dependencies: Vec::new(),
            session: None,
            checkpoint: None,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskSnapshot {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    pub instructions: String,
    pub priority: TaskPriority,
    pub queue_order: u64,
    pub dependencies: Vec<TaskId>,
    pub state: TaskState,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    pub session: Option<SessionRef>,
    pub checkpoint: Option<CheckpointRef>,
    pub current_attempt: Option<ExecutionAttemptId>,
    pub wait_reason: Option<WaitReason>,
    pub failure_reason: Option<FailureReason>,
    pub reconciliation: ReconciliationStatus,
    pub cancellation: CancellationState,
    pub attempts: Vec<AttemptRecord>,
}

#[derive(Clone, Debug)]
pub(crate) struct Task {
    pub(crate) id: TaskId,
    pub(crate) project_id: ProjectId,
    pub(crate) title: String,
    pub(crate) instructions: String,
    pub(crate) priority: TaskPriority,
    pub(crate) queue_order: u64,
    pub(crate) dependencies: std::collections::BTreeSet<TaskId>,
    pub(crate) state: TaskState,
    pub(crate) created_at_ms: u64,
    pub(crate) updated_at_ms: u64,
    pub(crate) session: Option<SessionRef>,
    pub(crate) checkpoint: Option<CheckpointRef>,
    pub(crate) current_attempt: Option<ExecutionAttemptId>,
    pub(crate) wait_reason: Option<WaitReason>,
    pub(crate) failure_reason: Option<FailureReason>,
    pub(crate) reconciliation: ReconciliationStatus,
    pub(crate) cancellation: CancellationState,
    pub(crate) wait_generation: u64,
    pub(crate) cancellation_generation: u64,
    pub(crate) attempts: VecDeque<AttemptRecord>,
}

impl Task {
    pub(crate) fn from_spec(spec: TaskSpec, queue_order: u64, now_ms: u64) -> Self {
        Self {
            id: spec.id,
            project_id: spec.project_id,
            title: spec.title,
            instructions: spec.instructions,
            priority: spec.priority,
            queue_order,
            dependencies: spec.dependencies.into_iter().collect(),
            state: TaskState::Backlog,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            session: spec.session,
            checkpoint: spec.checkpoint,
            current_attempt: None,
            wait_reason: None,
            failure_reason: None,
            reconciliation: ReconciliationStatus::NotRequired,
            cancellation: CancellationState::NotRequested,
            wait_generation: 0,
            cancellation_generation: 0,
            attempts: VecDeque::new(),
        }
    }

    pub(crate) fn snapshot(&self) -> TaskSnapshot {
        TaskSnapshot {
            id: self.id,
            project_id: self.project_id,
            title: self.title.clone(),
            instructions: self.instructions.clone(),
            priority: self.priority,
            queue_order: self.queue_order,
            dependencies: self.dependencies.iter().copied().collect(),
            state: self.state,
            created_at_ms: self.created_at_ms,
            updated_at_ms: self.updated_at_ms,
            session: self.session.clone(),
            checkpoint: self.checkpoint.clone(),
            current_attempt: self.current_attempt,
            wait_reason: self.wait_reason,
            failure_reason: self.failure_reason,
            reconciliation: self.reconciliation,
            cancellation: self.cancellation,
            attempts: self.attempts.iter().cloned().collect(),
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.state.holds_active_slot() || self.cancellation == CancellationState::Requested
    }

    pub(crate) fn set_state(&mut self, state: TaskState, now_ms: u64) {
        self.state = state;
        self.updated_at_ms = now_ms;
    }

    pub(crate) fn begin_attempt(
        &mut self,
        sequence: u64,
        now_ms: u64,
        history_capacity: usize,
    ) -> Result<ExecutionAttemptId, TaskError> {
        if history_capacity == 0 || self.attempts.len() >= history_capacity {
            if self.attempts.iter().any(|attempt| {
                matches!(
                    attempt.outcome,
                    AttemptOutcome::Running | AttemptOutcome::Unknown
                )
            }) {
                return Err(TaskError::CapacityExceeded);
            }
            self.attempts.pop_front();
        }
        let id = ExecutionAttemptId {
            task_id: self.id,
            sequence,
        };
        self.attempts.push_back(AttemptRecord {
            id,
            started_at_ms: now_ms,
            finished_at_ms: None,
            outcome: AttemptOutcome::Running,
            failure: None,
        });
        self.current_attempt = Some(id);
        self.failure_reason = None;
        self.reconciliation = ReconciliationStatus::NotRequired;
        self.cancellation = CancellationState::NotRequested;
        self.wait_reason = None;
        self.set_state(TaskState::Running, now_ms);
        Ok(id)
    }

    pub(crate) fn current_attempt_matches(&self, attempt: ExecutionAttemptId) -> bool {
        self.current_attempt == Some(attempt)
    }

    pub(crate) fn current_attempt_mut(&mut self) -> Option<&mut AttemptRecord> {
        let id = self.current_attempt?;
        self.attempts.iter_mut().find(|attempt| attempt.id == id)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskError {
    EmptyTitle,
    InvalidReference,
    DuplicateTask(TaskId),
    TaskNotFound(TaskId),
    CapacityExceeded,
    CounterOverflow,
    InvalidTransition { from: TaskState, to: TaskState },
    MetadataLocked,
    ActiveTask,
    DependencyMissing(TaskId),
    SelfDependency,
    DuplicateDependency(TaskId),
    DependencyCycle,
    DependencyBlocked(TaskId),
    NoEligibleTask,
    ActiveSlotOccupied,
    NoActiveTask,
    WrongAttempt(ExecutionAttemptId),
    StaleEvent,
    ApprovalMismatch,
    QuotaSignalMismatch,
    CancellationNotPending,
    ReconciliationRequired,
    ReconciliationMismatch,
    InvalidOperation,
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTitle => formatter.write_str("task title must not be empty"),
            Self::InvalidReference => formatter.write_str("reference must not be empty"),
            Self::DuplicateTask(id) => write!(formatter, "duplicate task: {}", id.0),
            Self::TaskNotFound(id) => write!(formatter, "task not found: {}", id.0),
            Self::CapacityExceeded => formatter.write_str("task capacity exceeded"),
            Self::CounterOverflow => formatter.write_str("task counter overflow"),
            Self::InvalidTransition { from, to } => {
                write!(formatter, "invalid transition: {from:?} -> {to:?}")
            }
            Self::MetadataLocked => formatter.write_str("active task metadata is locked"),
            Self::ActiveTask => formatter.write_str("task is active"),
            Self::DependencyMissing(id) => write!(formatter, "dependency missing: {}", id.0),
            Self::SelfDependency => formatter.write_str("task cannot depend on itself"),
            Self::DuplicateDependency(id) => write!(formatter, "duplicate dependency: {}", id.0),
            Self::DependencyCycle => formatter.write_str("dependency cycle detected"),
            Self::DependencyBlocked(id) => write!(formatter, "dependency blocked: {}", id.0),
            Self::NoEligibleTask => formatter.write_str("no eligible task"),
            Self::ActiveSlotOccupied => formatter.write_str("active execution slot occupied"),
            Self::NoActiveTask => formatter.write_str("no active task"),
            Self::WrongAttempt(attempt) => {
                write!(formatter, "wrong execution attempt: {attempt:?}")
            }
            Self::StaleEvent => formatter.write_str("stale event"),
            Self::ApprovalMismatch => formatter.write_str("approval signal mismatch"),
            Self::QuotaSignalMismatch => formatter.write_str("quota signal mismatch"),
            Self::CancellationNotPending => formatter.write_str("cancellation is not pending"),
            Self::ReconciliationRequired => formatter.write_str("outcome reconciliation required"),
            Self::ReconciliationMismatch => formatter.write_str("reconciliation identity mismatch"),
            Self::InvalidOperation => formatter.write_str("invalid task operation"),
        }
    }
}

impl std::error::Error for TaskError {}
