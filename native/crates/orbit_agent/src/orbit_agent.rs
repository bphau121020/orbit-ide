pub mod checkpoint;
pub mod domain;
pub mod failure;
pub mod journal;
pub mod recovery;

pub use checkpoint::{
    ActionId, CheckpointError, CheckpointId, CheckpointLedger, CheckpointLedgerError,
    CheckpointMetadata, ContextBudgetMetadata, ExecutionAttemptId, FileReference, LogicalTaskId,
    ModelRequestRef, ProgressSummary, RecoverySafetyState, SessionRef,
};
pub use domain::{
    DomainCoordinator, DomainError, DomainRecoveryDecision, NetworkAttemptId, RecoveryBinding,
};
pub use failure::{
    FailoverEligibility, FailureCategory, FailureClassification, RecoverySafety, Retryability,
};
pub use journal::{
    JournalError, JournalStatus, ToolActionRecord, ToolEffect, ToolExecutionJournal,
};
pub use recovery::{
    CancellationState, ContextHandoff, CostEligibility, EligibleModel, ModelAvailability,
    ReconciledOutcome, ReconciliationEvidence, RecoveryBudget, RecoveryDecision, RecoveryInput,
    RoutingContext, decide_recovery,
};
