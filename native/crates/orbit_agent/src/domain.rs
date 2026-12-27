use crate::checkpoint::{CheckpointError, CheckpointMetadata, RecoverySafetyState};
use crate::failure::{FailureCategory, FailureClassification, RecoverySafety};
use crate::journal::ToolExecutionJournal;
use crate::recovery::{RecoveryBudget, RecoveryDecision};
use orbit_core::LocalFirstPolicy;
use orbit_models::{
    ModelKey, ModelRecord, ModelRegistry, PerformanceSample, PerformanceSummary, PerformanceUpdate,
    QuotaObservation, RateLimitObservation, RegistryError, RoutingDecision, RoutingRequest,
    RoutingState, UsageError, UsageEvent, UsageSummary, UsageUpdate,
};
use orbit_tasks::{
    CancellationToken, ExecutionAttemptId, FailureReason, QueueReadModel, ReconciliationOutcome,
    ReconciliationToken, SequentialScheduler, SignalToken, TaskError, TaskId, TaskSnapshot,
    TaskSpec,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct NetworkAttemptId(u64);

impl NetworkAttemptId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryBinding {
    pub task_id: TaskId,
    pub attempt: ExecutionAttemptId,
    pub network_attempt: NetworkAttemptId,
    pub model: Option<ModelKey>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DomainRecoveryDecision {
    RetryCurrentModel {
        binding: RecoveryBinding,
        model: ModelKey,
    },
    SwitchModel {
        binding: RecoveryBinding,
        model: ModelKey,
    },
    WaitForQuota,
    WaitForProvider,
    WaitForApproval,
    WaitForUser,
    RequireOutcomeReconciliation,
    PrepareCheckpoint,
    FailTask,
    NoSafeRecovery,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DomainError {
    Task(TaskError),
    Checkpoint(CheckpointError),
    NoActiveExecution,
    StaleRecoveryDecision,
    StaleCheckpoint,
    ModelNotEligible(ModelKey),
    BudgetExhausted,
    Usage(UsageError),
    InvalidCoordinationState,
}

impl From<TaskError> for DomainError {
    fn from(error: TaskError) -> Self {
        Self::Task(error)
    }
}

impl From<CheckpointError> for DomainError {
    fn from(error: CheckpointError) -> Self {
        Self::Checkpoint(error)
    }
}

pub struct DomainCoordinator {
    scheduler: SequentialScheduler,
    registry: ModelRegistry,
    budget: RecoveryBudget,
    binding: Option<RecoveryBinding>,
    excluded_models: BTreeSet<ModelKey>,
    next_network_attempt: u64,
}

impl DomainCoordinator {
    pub(crate) fn observe_network_attempt(&mut self, id: u64) {
        self.next_network_attempt = self.next_network_attempt.max(id);
    }

    pub fn new(
        task_capacity: usize,
        attempt_history_capacity: usize,
        model_capacity: usize,
        budget: RecoveryBudget,
    ) -> Self {
        Self {
            scheduler: SequentialScheduler::new(task_capacity, attempt_history_capacity),
            registry: ModelRegistry::new(model_capacity),
            budget,
            binding: None,
            excluded_models: BTreeSet::new(),
            next_network_attempt: 0,
        }
    }

    pub fn create_task(
        &mut self,
        spec: TaskSpec,
        now_ms: u64,
    ) -> Result<TaskSnapshot, DomainError> {
        self.scheduler
            .create_task(spec, now_ms)
            .map_err(DomainError::from)
    }

    pub fn start_task(
        &mut self,
        task_id: TaskId,
        now_ms: u64,
    ) -> Result<RecoveryBinding, DomainError> {
        let network_attempt = NetworkAttemptId(
            self.next_network_attempt
                .checked_add(1)
                .ok_or(DomainError::InvalidCoordinationState)?,
        );
        let attempt = self.scheduler.start(task_id, now_ms)?;
        self.next_network_attempt = network_attempt.0;
        let binding = RecoveryBinding {
            task_id,
            attempt,
            network_attempt,
            model: None,
        };
        self.binding = Some(binding.clone());
        Ok(binding)
    }

    pub fn start_next(&mut self, now_ms: u64) -> Result<Option<RecoveryBinding>, DomainError> {
        let network_attempt = NetworkAttemptId(
            self.next_network_attempt
                .checked_add(1)
                .ok_or(DomainError::InvalidCoordinationState)?,
        );
        let Some(attempt) = self.scheduler.start_next(now_ms)? else {
            return Ok(None);
        };
        self.next_network_attempt = network_attempt.0;
        let binding = RecoveryBinding {
            task_id: attempt.task_id,
            attempt,
            network_attempt,
            model: None,
        };
        self.binding = Some(binding.clone());
        Ok(Some(binding))
    }

    pub fn register_model(&mut self, record: ModelRecord) -> Result<(), DomainError> {
        self.registry
            .register(record)
            .map_err(|_| DomainError::InvalidCoordinationState)
    }

    pub fn update_quota(&mut self, observation: QuotaObservation) {
        let _ = self.registry.update_quota(observation);
    }

    pub fn update_rate_limit(&mut self, observation: RateLimitObservation) {
        let _ = self.registry.update_rate_limit(observation);
    }

    pub fn record_usage(&mut self, event: UsageEvent) -> Result<UsageUpdate, DomainError> {
        self.registry
            .record_usage(event)
            .map_err(|error| match error {
                RegistryError::Usage(error) => DomainError::Usage(error),
                _ => DomainError::InvalidCoordinationState,
            })
    }

    pub fn usage_summary(&self) -> Result<UsageSummary, DomainError> {
        self.registry.usage().summary().map_err(DomainError::Usage)
    }

    pub fn record_performance(
        &mut self,
        key: ModelKey,
        sample: PerformanceSample,
    ) -> PerformanceUpdate {
        self.registry.record_performance(key, sample)
    }

    pub fn performance_summary(&self, key: &ModelKey) -> PerformanceSummary {
        self.registry.performance_summary(key)
    }

    pub fn route(&self, request: &RoutingRequest) -> RoutingDecision {
        self.route_with_exclusions(request)
    }

    pub fn select_model(
        &mut self,
        request: &RoutingRequest,
    ) -> Result<RoutingDecision, DomainError> {
        let decision = self.route_with_exclusions(request);
        let Some(model) = decision.selected.clone() else {
            return Ok(decision);
        };
        let binding = self.binding.clone().ok_or(DomainError::NoActiveExecution)?;
        self.binding = Some(RecoveryBinding {
            model: Some(model),
            ..binding
        });
        Ok(decision)
    }

    pub fn active_binding(&self) -> Option<RecoveryBinding> {
        self.binding.clone()
    }

    pub fn model_registry(&self) -> &ModelRegistry {
        &self.registry
    }

    pub fn task_read_model(&self) -> QueueReadModel {
        self.scheduler.read_model()
    }

    pub fn pause(&mut self, now_ms: u64) -> Result<(), DomainError> {
        self.scheduler
            .pause_active(now_ms)
            .map_err(DomainError::from)
    }

    pub fn resume(&mut self, now_ms: u64) -> Result<(), DomainError> {
        self.scheduler
            .resume_active(now_ms)
            .map_err(DomainError::from)
    }

    pub fn budget(&self) -> &RecoveryBudget {
        &self.budget
    }

    pub fn snapshot(&self, task_id: TaskId) -> Result<TaskSnapshot, DomainError> {
        self.scheduler.snapshot(task_id).map_err(DomainError::from)
    }

    pub fn begin_quota_wait(&mut self, now_ms: u64) -> Result<SignalToken, DomainError> {
        self.scheduler
            .begin_quota_wait(now_ms)
            .map_err(DomainError::from)
    }

    pub fn begin_approval_wait(&mut self, now_ms: u64) -> Result<SignalToken, DomainError> {
        self.scheduler
            .begin_approval_wait(now_ms)
            .map_err(DomainError::from)
    }

    pub fn approve(&mut self, token: SignalToken, now_ms: u64) -> Result<(), DomainError> {
        self.scheduler
            .approve(token, now_ms)
            .map_err(DomainError::from)
    }

    pub fn request_cancellation(&mut self, now_ms: u64) -> Result<CancellationToken, DomainError> {
        self.scheduler
            .request_cancellation(now_ms)
            .map_err(DomainError::from)
    }

    pub fn confirm_cancellation(
        &mut self,
        token: CancellationToken,
        now_ms: u64,
    ) -> Result<(), DomainError> {
        self.scheduler
            .confirm_cancellation(token, now_ms)
            .map_err(DomainError::from)
    }

    pub fn mark_outcome_unknown(
        &mut self,
        now_ms: u64,
    ) -> Result<ReconciliationToken, DomainError> {
        self.scheduler
            .mark_outcome_unknown(now_ms)
            .map_err(DomainError::from)
    }

    pub fn reconcile(
        &mut self,
        token: ReconciliationToken,
        outcome: ReconciliationOutcome,
        now_ms: u64,
    ) -> Result<(), DomainError> {
        self.scheduler
            .reconcile(token, outcome, now_ms)
            .map_err(DomainError::from)?;
        if outcome != ReconciliationOutcome::Unresolved {
            self.binding = None;
        }
        Ok(())
    }

    pub fn complete(&mut self, now_ms: u64) -> Result<(), DomainError> {
        self.scheduler
            .complete_active(now_ms)
            .map_err(DomainError::from)?;
        self.binding = None;
        Ok(())
    }

    pub fn fail(&mut self, reason: FailureReason, now_ms: u64) -> Result<(), DomainError> {
        self.scheduler
            .fail_active(reason, now_ms)
            .map_err(DomainError::from)?;
        self.binding = None;
        Ok(())
    }

    pub fn evaluate_recovery(
        &self,
        failure: &FailureClassification,
        checkpoint: Option<&CheckpointMetadata>,
        journal: &ToolExecutionJournal,
        request: &RoutingRequest,
    ) -> Result<DomainRecoveryDecision, DomainError> {
        let binding = self.binding.clone().ok_or(DomainError::NoActiveExecution)?;
        let snapshot = self.scheduler.snapshot(binding.task_id)?;
        if snapshot.current_attempt != Some(binding.attempt) {
            return Err(DomainError::StaleRecoveryDecision);
        }
        if let Some(checkpoint) = checkpoint {
            checkpoint.validate()?;
            if checkpoint.task_id != binding.task_id || checkpoint.attempt_id != binding.attempt {
                return Err(DomainError::StaleCheckpoint);
            }
            if checkpoint.recovery_safety == RecoverySafetyState::RequiresReconciliation {
                return Ok(DomainRecoveryDecision::RequireOutcomeReconciliation);
            }
        } else {
            return Ok(DomainRecoveryDecision::PrepareCheckpoint);
        }
        if snapshot.cancellation == orbit_tasks::CancellationState::Requested {
            return Ok(DomainRecoveryDecision::WaitForUser);
        }
        if snapshot.state == orbit_tasks::TaskState::WaitingApproval {
            return Ok(DomainRecoveryDecision::WaitForApproval);
        }
        if !journal
            .unresolved_actions(&binding.task_id, &binding.attempt)
            .is_empty()
            || journal.has_possible_partial_failure(&binding.task_id, &binding.attempt)
        {
            return Ok(DomainRecoveryDecision::RequireOutcomeReconciliation);
        }
        if failure.recovery_safety == RecoverySafety::Blocked {
            return Ok(DomainRecoveryDecision::NoSafeRecovery);
        }
        if failure.recovery_safety == RecoverySafety::RequiresReconciliation {
            return Ok(DomainRecoveryDecision::RequireOutcomeReconciliation);
        }

        let routing = self.route_with_exclusions(request);
        if matches!(
            failure.category,
            FailureCategory::RateLimited | FailureCategory::QuotaExhausted
        ) {
            return Ok(self.failover_or_wait(binding, routing, true));
        }
        if matches!(
            failure.category,
            FailureCategory::ProviderUnavailable
                | FailureCategory::ModelUnavailable
                | FailureCategory::NetworkFailure
                | FailureCategory::Timeout
                | FailureCategory::UnknownProviderError
        ) {
            return Ok(self.failover_or_wait(binding, routing, false));
        }
        if matches!(
            failure.category,
            FailureCategory::InvalidRequest | FailureCategory::ContextLimitExceeded
        ) {
            return Ok(DomainRecoveryDecision::FailTask);
        }
        if failure.retryability == crate::Retryability::Retryable {
            if let Some(model) = binding.model.clone() {
                if routing.selected.as_ref() == Some(&model) && self.budget.retries_available() {
                    return Ok(DomainRecoveryDecision::RetryCurrentModel { binding, model });
                }
            }
        }
        if !self.budget.retries_available() && !self.budget.failovers_available() {
            return Ok(DomainRecoveryDecision::FailTask);
        }
        Ok(match routing.state {
            RoutingState::WaitingForQuota => DomainRecoveryDecision::WaitForQuota,
            RoutingState::WaitingForProvider => DomainRecoveryDecision::WaitForProvider,
            RoutingState::WaitingForUser => DomainRecoveryDecision::WaitForUser,
            _ => DomainRecoveryDecision::NoSafeRecovery,
        })
    }

    pub fn accept_transition(
        &mut self,
        decision: &DomainRecoveryDecision,
        request: &RoutingRequest,
    ) -> Result<RecoveryBinding, DomainError> {
        let current = self.binding.clone().ok_or(DomainError::NoActiveExecution)?;
        let snapshot = self.scheduler.snapshot(current.task_id)?;
        if snapshot.current_attempt != Some(current.attempt)
            || snapshot.cancellation == orbit_tasks::CancellationState::Requested
        {
            return Err(DomainError::StaleRecoveryDecision);
        }
        let (model, failover) = match decision {
            DomainRecoveryDecision::RetryCurrentModel { binding, model } => {
                if *binding != current || current.model.as_ref() != Some(model) {
                    return Err(DomainError::StaleRecoveryDecision);
                }
                (model.clone(), false)
            }
            DomainRecoveryDecision::SwitchModel { binding, model } => {
                if *binding != current || self.excluded_models.contains(model) {
                    return Err(DomainError::StaleRecoveryDecision);
                }
                (model.clone(), true)
            }
            _ => return Err(DomainError::InvalidCoordinationState),
        };
        let mut validation_request = request.clone();
        validation_request.preferred_model = Some(model.clone());
        let routing = self.route_with_exclusions(&validation_request);
        if routing.selected.as_ref() != Some(&model) {
            return Err(DomainError::ModelNotEligible(model));
        }
        let next = NetworkAttemptId(
            self.next_network_attempt
                .checked_add(1)
                .ok_or(DomainError::InvalidCoordinationState)?,
        );
        let accepted = if failover {
            self.budget.consume_failover()
        } else {
            self.budget.consume_retry()
        };
        if !accepted {
            return Err(DomainError::BudgetExhausted);
        }
        if failover {
            if let Some(previous) = current.model {
                self.excluded_models.insert(previous.clone());
                self.budget.exclude_model(previous.to_string());
            }
        }
        self.next_network_attempt = next.0;
        let updated = RecoveryBinding {
            network_attempt: next,
            model: Some(model),
            ..current
        };
        self.binding = Some(updated.clone());
        Ok(updated)
    }

    pub fn revalidate_quota(
        &mut self,
        token: SignalToken,
        checkpoint: &CheckpointMetadata,
        journal: &ToolExecutionJournal,
        request: &RoutingRequest,
        now_ms: u64,
    ) -> Result<(), DomainError> {
        let binding = self.binding.clone().ok_or(DomainError::NoActiveExecution)?;
        checkpoint.validate()?;
        if checkpoint.task_id != binding.task_id || checkpoint.attempt_id != binding.attempt {
            return Err(DomainError::StaleCheckpoint);
        }
        if !journal
            .unresolved_actions(&binding.task_id, &binding.attempt)
            .is_empty()
        {
            return Err(DomainError::InvalidCoordinationState);
        }
        if self.scheduler.snapshot(binding.task_id)?.cancellation
            == orbit_tasks::CancellationState::Requested
        {
            return Err(DomainError::InvalidCoordinationState);
        }
        let routing = self.route_with_exclusions(request);
        if routing.selected.as_ref() != binding.model.as_ref() {
            return Err(DomainError::ModelNotEligible(
                binding.model.ok_or(DomainError::InvalidCoordinationState)?,
            ));
        }
        self.scheduler.quota_revalidated(token, now_ms)?;
        Ok(())
    }

    pub fn can_restart_resume(
        checkpoint: Option<&CheckpointMetadata>,
        durable_evidence: bool,
    ) -> bool {
        durable_evidence
            && checkpoint.is_some_and(|checkpoint| {
                checkpoint.recovery_safety == RecoverySafetyState::ReadyToResume
            })
    }

    fn route_with_exclusions(&self, request: &RoutingRequest) -> RoutingDecision {
        let mut request = request.clone();
        request.zero_cost_lock = LocalFirstPolicy::zero_cost_lock_enabled();
        request
            .excluded_models
            .extend(self.excluded_models.iter().cloned());
        self.registry.route(&request)
    }

    fn failover_or_wait(
        &self,
        binding: RecoveryBinding,
        routing: RoutingDecision,
        quota_failure: bool,
    ) -> DomainRecoveryDecision {
        if !self.budget.retries_available() && !self.budget.failovers_available() {
            return DomainRecoveryDecision::FailTask;
        }
        if let Some(model) = routing.selected {
            if !quota_failure
                && binding.model.as_ref() == Some(&model)
                && self.budget.retries_available()
            {
                return DomainRecoveryDecision::RetryCurrentModel { binding, model };
            }
            if binding.model.as_ref() != Some(&model) && self.budget.failovers_available() {
                return DomainRecoveryDecision::SwitchModel { binding, model };
            }
        }
        if quota_failure || routing.state == RoutingState::WaitingForQuota {
            DomainRecoveryDecision::WaitForQuota
        } else if routing.state == RoutingState::WaitingForProvider {
            DomainRecoveryDecision::WaitForProvider
        } else {
            DomainRecoveryDecision::NoSafeRecovery
        }
    }
}

impl From<DomainRecoveryDecision> for RecoveryDecision {
    fn from(decision: DomainRecoveryDecision) -> Self {
        match decision {
            DomainRecoveryDecision::RetryCurrentModel { .. } => Self::RetryCurrentModel,
            DomainRecoveryDecision::SwitchModel { model, .. } => {
                Self::SwitchToEligibleModel(model.to_string())
            }
            DomainRecoveryDecision::WaitForQuota => Self::WaitForQuota,
            DomainRecoveryDecision::WaitForProvider => Self::WaitForProvider,
            DomainRecoveryDecision::WaitForApproval => Self::WaitForUser,
            DomainRecoveryDecision::WaitForUser => Self::WaitForUser,
            DomainRecoveryDecision::RequireOutcomeReconciliation => {
                Self::RequireOutcomeReconciliation
            }
            DomainRecoveryDecision::PrepareCheckpoint => Self::RequireCheckpointPreparation,
            DomainRecoveryDecision::FailTask => Self::FailTask,
            DomainRecoveryDecision::NoSafeRecovery => Self::NoSafeRecovery,
        }
    }
}
