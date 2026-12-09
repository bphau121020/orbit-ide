use std::collections::{BTreeSet, VecDeque};
use std::fmt;

macro_rules! string_identity {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, CheckpointError> {
                let value = value.into();
                if value.trim().is_empty() {
                    return Err(CheckpointError::EmptyIdentity(stringify!($name)));
                }
                Ok(Self(value))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

string_identity!(CheckpointId);
string_identity!(LogicalTaskId);
string_identity!(ExecutionAttemptId);
string_identity!(SessionRef);
string_identity!(ModelRequestRef);
string_identity!(ActionId);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoverySafetyState {
    Prepared,
    ReadyToResume,
    RequiresReconciliation,
    Invalid,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgressSummary {
    pub completed_steps: Vec<String>,
    pub remaining_work: Vec<String>,
    pub unresolved_issues: Vec<String>,
}

impl ProgressSummary {
    pub fn empty() -> Self {
        Self {
            completed_steps: Vec::new(),
            remaining_work: Vec::new(),
            unresolved_issues: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileReference {
    pub path: String,
    pub symbol: Option<String>,
}

impl FileReference {
    pub fn new(path: impl Into<String>, symbol: Option<String>) -> Result<Self, CheckpointError> {
        let path = path.into();
        if path.trim().is_empty() {
            return Err(CheckpointError::EmptyField("file path"));
        }
        Ok(Self { path, symbol })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextBudgetMetadata {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub context_window: Option<u64>,
    pub remaining_tokens: Option<u64>,
}

impl ContextBudgetMetadata {
    pub fn validate(&self) -> Result<(), CheckpointError> {
        if let (Some(window), Some(remaining)) = (self.context_window, self.remaining_tokens) {
            if remaining > window {
                return Err(CheckpointError::InvalidContextBudget);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckpointMetadata {
    pub checkpoint_id: CheckpointId,
    pub task_id: LogicalTaskId,
    pub attempt_id: ExecutionAttemptId,
    pub session_ref: SessionRef,
    pub model_request_ref: Option<ModelRequestRef>,
    pub sequence: u64,
    pub created_at_unix_seconds: u64,
    pub completed_actions: Vec<ActionId>,
    pub pending_actions: Vec<ActionId>,
    pub task_objective: String,
    pub progress: ProgressSummary,
    pub relevant_files: Vec<FileReference>,
    pub context_budget: ContextBudgetMetadata,
    pub recovery_safety: RecoverySafetyState,
}

impl CheckpointMetadata {
    pub fn validate(&self) -> Result<(), CheckpointError> {
        if self.task_objective.trim().is_empty() {
            return Err(CheckpointError::EmptyField("task objective"));
        }
        self.context_budget.validate()?;
        let completed: BTreeSet<_> = self.completed_actions.iter().collect();
        let pending: BTreeSet<_> = self.pending_actions.iter().collect();
        if completed.len() != self.completed_actions.len() {
            return Err(CheckpointError::DuplicateAction);
        }
        if pending.len() != self.pending_actions.len() {
            return Err(CheckpointError::DuplicateAction);
        }
        if completed.intersection(&pending).next().is_some() {
            return Err(CheckpointError::ActionInCompletedAndPending);
        }
        if self.recovery_safety == RecoverySafetyState::Invalid {
            return Err(CheckpointError::InvalidRecoverySafety);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckpointError {
    EmptyIdentity(&'static str),
    EmptyField(&'static str),
    InvalidContextBudget,
    DuplicateAction,
    ActionInCompletedAndPending,
    InvalidRecoverySafety,
}

impl fmt::Display for CheckpointError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentity(name) => write!(formatter, "empty identity: {name}"),
            Self::EmptyField(name) => write!(formatter, "empty field: {name}"),
            Self::InvalidContextBudget => formatter.write_str("invalid context budget"),
            Self::DuplicateAction => formatter.write_str("duplicate action reference"),
            Self::ActionInCompletedAndPending => {
                formatter.write_str("action is both completed and pending")
            }
            Self::InvalidRecoverySafety => formatter.write_str("invalid recovery safety state"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckpointLedgerError {
    Invalid(CheckpointError),
    CapacityExceeded { capacity: usize },
}

pub struct CheckpointLedger {
    capacity: usize,
    entries: VecDeque<CheckpointMetadata>,
}

impl CheckpointLedger {
    pub fn new(capacity: usize) -> Result<Self, CheckpointLedgerError> {
        if capacity == 0 {
            return Err(CheckpointLedgerError::CapacityExceeded { capacity });
        }
        Ok(Self {
            capacity,
            entries: VecDeque::new(),
        })
    }

    pub fn insert(&mut self, checkpoint: CheckpointMetadata) -> Result<(), CheckpointLedgerError> {
        checkpoint
            .validate()
            .map_err(CheckpointLedgerError::Invalid)?;
        if self.entries.len() >= self.capacity {
            return Err(CheckpointLedgerError::CapacityExceeded {
                capacity: self.capacity,
            });
        }
        self.entries.push_back(checkpoint);
        Ok(())
    }

    pub fn get(&self, checkpoint_id: &CheckpointId) -> Option<&CheckpointMetadata> {
        self.entries
            .iter()
            .find(|checkpoint| &checkpoint.checkpoint_id == checkpoint_id)
    }

    pub fn latest_for_task(&self, task_id: &LogicalTaskId) -> Option<&CheckpointMetadata> {
        self.entries
            .iter()
            .filter(|checkpoint| &checkpoint.task_id == task_id)
            .max_by_key(|checkpoint| checkpoint.sequence)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
