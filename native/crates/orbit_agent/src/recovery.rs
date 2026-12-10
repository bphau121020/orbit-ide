use crate::checkpoint::{
    ActionId, CheckpointId, CheckpointMetadata, ExecutionAttemptId, FileReference, LogicalTaskId,
    RecoverySafetyState,
};
use crate::failure::{FailureCategory, FailureClassification, RecoverySafety, Retryability};
use crate::journal::{JournalStatus, ToolEffect, ToolExecutionJournal};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CancellationState {
    NotRequested,
    Pending,
    Confirmed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CostEligibility {
    FreeVerified,
    Paid,
    Unknown,
    Unverified,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelAvailability {
    Available,
    Unavailable,
    RateLimited,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EligibleModel {
    pub model_id: String,
    pub availability: ModelAvailability,
    pub cost: CostEligibility,
    pub revalidated: bool,
}

impl EligibleModel {
    fn eligible_for(&self, zero_cost_lock: bool, excluded: &BTreeSet<String>) -> bool {
        if !self.revalidated
            || self.availability != ModelAvailability::Available
            || excluded.contains(&self.model_id)
        {
            return false;
        }
        !zero_cost_lock || self.cost == CostEligibility::FreeVerified
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutingContext {
    pub zero_cost_lock: bool,
    pub current_model: Option<EligibleModel>,
    pub replacement_model: Option<EligibleModel>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryBudget {
    pub max_retries: u32,
    pub retries_used: u32,
    pub max_failovers: u32,
    pub failovers_used: u32,
    pub excluded_models: BTreeSet<String>,
}

impl RecoveryBudget {
    pub fn retries_available(&self) -> bool {
        self.retries_used < self.max_retries
    }

    pub fn failovers_available(&self) -> bool {
        self.failovers_used < self.max_failovers
    }

    pub fn consume_retry(&mut self) -> bool {
        if !self.retries_available() {
            return false;
        }
        self.retries_used += 1;
        true
    }

    pub fn consume_failover(&mut self) -> bool {
        if !self.failovers_available() {
            return false;
        }
        self.failovers_used += 1;
        true
    }

    pub fn exclude_model(&mut self, model_id: impl Into<String>) {
        self.excluded_models.insert(model_id.into());
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReconciledOutcome {
    Completed,
    NoSideEffect,
    PartialSideEffect,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReconciliationEvidence {
    pub action_id: ActionId,
    pub task_id: LogicalTaskId,
    pub attempt_id: ExecutionAttemptId,
    pub outcome: ReconciledOutcome,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoveryDecision {
    RetryCurrentModel,
    SwitchToEligibleModel(String),
    WaitForQuota,
    WaitForProvider,
    WaitForUser,
    RequireOutcomeReconciliation,
    RequireCheckpointPreparation,
    CancelTask,
    FailTask,
    NoSafeRecovery,
}

pub struct RecoveryInput<'a> {
    pub task_id: &'a LogicalTaskId,
    pub attempt_id: &'a ExecutionAttemptId,
    pub failure: &'a FailureClassification,
    pub checkpoint: Option<&'a CheckpointMetadata>,
    pub journal: &'a ToolExecutionJournal,
    pub cancellation: CancellationState,
    pub routing: &'a RoutingContext,
    pub budget: &'a RecoveryBudget,
    pub reconciliation: Option<&'a ReconciliationEvidence>,
}

pub fn decide_recovery(input: RecoveryInput<'_>) -> RecoveryDecision {
    if let Some(checkpoint) = input.checkpoint {
        if &checkpoint.task_id != input.task_id || &checkpoint.attempt_id != input.attempt_id {
            return RecoveryDecision::NoSafeRecovery;
        }
        if matches!(
            checkpoint.recovery_safety,
            crate::checkpoint::RecoverySafetyState::Invalid
        ) {
            return RecoveryDecision::NoSafeRecovery;
        }
    }

    if input.cancellation == CancellationState::Confirmed {
        return RecoveryDecision::CancelTask;
    }
    if input.cancellation == CancellationState::Pending {
        return RecoveryDecision::WaitForUser;
    }

    let reconciliation_matches = input.reconciliation.is_some_and(|evidence| {
        &evidence.task_id == input.task_id
            && &evidence.attempt_id == input.attempt_id
            && input.journal.entries().any(|entry| {
                &entry.action_id == &evidence.action_id
                    && &entry.task_id == input.task_id
                    && &entry.attempt_id == input.attempt_id
            })
    });
    let unresolved = input
        .journal
        .unresolved_actions(input.task_id, input.attempt_id);
    if unresolved.len() > 1 {
        return RecoveryDecision::RequireOutcomeReconciliation;
    }
    if !unresolved.is_empty()
        && (!reconciliation_matches
            || !input
                .reconciliation
                .is_some_and(|evidence| unresolved.contains(&evidence.action_id)))
    {
        return RecoveryDecision::RequireOutcomeReconciliation;
    }
    if input.checkpoint.is_some_and(|checkpoint| {
        checkpoint.recovery_safety == RecoverySafetyState::RequiresReconciliation
    }) && !reconciliation_matches
    {
        return RecoveryDecision::RequireOutcomeReconciliation;
    }
    if input
        .journal
        .has_possible_partial_failure(input.task_id, input.attempt_id)
    {
        if !reconciliation_matches {
            return RecoveryDecision::RequireOutcomeReconciliation;
        }
        if input
            .reconciliation
            .is_some_and(|evidence| evidence.outcome == ReconciledOutcome::PartialSideEffect)
        {
            return RecoveryDecision::WaitForUser;
        }
    }

    if matches!(input.failure.recovery_safety, RecoverySafety::Blocked) {
        return RecoveryDecision::NoSafeRecovery;
    }
    if matches!(
        input.failure.recovery_safety,
        RecoverySafety::RequiresReconciliation
    ) && !reconciliation_matches
    {
        return RecoveryDecision::RequireOutcomeReconciliation;
    }
    if input.checkpoint.is_none() {
        return RecoveryDecision::RequireCheckpointPreparation;
    }

    if input.failure.category == FailureCategory::UserCancellation {
        return RecoveryDecision::WaitForUser;
    }

    if matches!(
        input.failure.category,
        FailureCategory::RateLimited | FailureCategory::QuotaExhausted
    ) {
        if input.budget.failovers_available() {
            if let Some(model) = input.routing.replacement_model.as_ref() {
                if model.eligible_for(input.routing.zero_cost_lock, &input.budget.excluded_models) {
                    return RecoveryDecision::SwitchToEligibleModel(model.model_id.clone());
                }
            }
        }
        return RecoveryDecision::WaitForQuota;
    }

    if matches!(
        input.failure.category,
        FailureCategory::ProviderUnavailable
            | FailureCategory::ModelUnavailable
            | FailureCategory::NetworkFailure
            | FailureCategory::Timeout
            | FailureCategory::UnknownProviderError
    ) {
        if input.budget.failovers_available() {
            if let Some(model) = input.routing.replacement_model.as_ref() {
                if model.eligible_for(input.routing.zero_cost_lock, &input.budget.excluded_models) {
                    return RecoveryDecision::SwitchToEligibleModel(model.model_id.clone());
                }
            }
        }
        return RecoveryDecision::WaitForProvider;
    }

    if input.failure.retryability == Retryability::Retryable
        && input.budget.retries_available()
        && input.routing.current_model.as_ref().is_some_and(|model| {
            model.eligible_for(input.routing.zero_cost_lock, &input.budget.excluded_models)
        })
    {
        return RecoveryDecision::RetryCurrentModel;
    }

    if matches!(
        input.failure.category,
        FailureCategory::InvalidRequest | FailureCategory::ContextLimitExceeded
    ) {
        return RecoveryDecision::FailTask;
    }
    if !input.budget.retries_available() && !input.budget.failovers_available() {
        return RecoveryDecision::FailTask;
    }
    RecoveryDecision::NoSafeRecovery
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolOutcomeSummary {
    pub action_id: ActionId,
    pub status: JournalStatus,
    pub effect: ToolEffect,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextHandoff {
    pub checkpoint_id: CheckpointId,
    pub task_objective: String,
    pub confirmed_completed_steps: Vec<String>,
    pub remaining_work: Vec<String>,
    pub relevant_files: Vec<FileReference>,
    pub constraints: Vec<String>,
    pub tool_outcomes: Vec<ToolOutcomeSummary>,
    pub unresolved_issues: Vec<String>,
}

impl ContextHandoff {
    pub fn from_checkpoint(
        checkpoint: &CheckpointMetadata,
        constraints: Vec<String>,
        tool_outcomes: Vec<ToolOutcomeSummary>,
    ) -> Self {
        Self {
            checkpoint_id: checkpoint.checkpoint_id.clone(),
            task_objective: checkpoint.task_objective.clone(),
            confirmed_completed_steps: checkpoint.progress.completed_steps.clone(),
            remaining_work: checkpoint.progress.remaining_work.clone(),
            relevant_files: checkpoint.relevant_files.clone(),
            constraints,
            tool_outcomes,
            unresolved_issues: checkpoint.progress.unresolved_issues.clone(),
        }
    }
}
