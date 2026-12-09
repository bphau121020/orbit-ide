use orbit_agent::{
    decide_recovery, ActionId, CancellationState, CheckpointId, CheckpointLedger,
    CheckpointMetadata, ContextBudgetMetadata, CostEligibility, EligibleModel,
    ExecutionAttemptId, FailureCategory, FailureClassification, JournalStatus, LogicalTaskId,
    ModelAvailability, ProgressSummary, RecoveryBudget, RecoveryDecision, RecoveryInput,
    RecoverySafety, RecoverySafetyState, RoutingContext, SessionRef, ToolActionRecord,
    ToolEffect, ToolExecutionJournal,
};

fn checkpoint(task_id: &LogicalTaskId, attempt_id: &ExecutionAttemptId) -> CheckpointMetadata {
    CheckpointMetadata {
        checkpoint_id: CheckpointId::new("checkpoint-1").unwrap(),
        task_id: task_id.clone(),
        attempt_id: attempt_id.clone(),
        session_ref: SessionRef::new("session-1").unwrap(),
        model_request_ref: None,
        sequence: 1,
        created_at_unix_seconds: 1,
        completed_actions: Vec::new(),
        pending_actions: Vec::new(),
        task_objective: "recover task".to_string(),
        progress: ProgressSummary::empty(),
        relevant_files: Vec::new(),
        context_budget: ContextBudgetMetadata {
            input_tokens: Some(100),
            output_tokens: Some(20),
            context_window: Some(1000),
            remaining_tokens: Some(880),
        },
        recovery_safety: RecoverySafetyState::ReadyToResume,
    }
}

fn routing() -> RoutingContext {
    RoutingContext {
        zero_cost_lock: true,
        current_model: Some(EligibleModel {
            model_id: "model-current".to_string(),
            availability: ModelAvailability::Available,
            cost: CostEligibility::FreeVerified,
            revalidated: true,
        }),
        replacement_model: Some(EligibleModel {
            model_id: "model-replacement".to_string(),
            availability: ModelAvailability::Available,
            cost: CostEligibility::FreeVerified,
            revalidated: true,
        }),
    }
}

#[test]
fn checkpoint_ledger_is_typed_and_bounded_without_eviction() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let mut ledger = CheckpointLedger::new(1).unwrap();
    ledger.insert(checkpoint(&task, &attempt)).unwrap();
    assert!(ledger.insert(checkpoint(&task, &attempt)).is_err());
    assert_eq!(ledger.len(), 1);
}

#[test]
fn journal_rejects_stale_identity_and_preserves_unknown_outcome() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let other_task = LogicalTaskId::new("task-2").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let action = ActionId::new("action-1").unwrap();
    let mut journal = ToolExecutionJournal::new(4).unwrap();
    journal
        .record(ToolActionRecord::planned(
            action.clone(),
            task.clone(),
            attempt.clone(),
            ToolEffect::ExternalSideEffect,
            1,
        ))
        .unwrap();
    assert!(journal
        .transition(&action, &other_task, &attempt, JournalStatus::Started)
        .is_err());
    journal
        .transition(&action, &task, &attempt, JournalStatus::Started)
        .unwrap();
    journal
        .transition(&action, &task, &attempt, JournalStatus::OutcomeUnknown)
        .unwrap();
    assert!(journal.has_unresolved(&task, &attempt));
}

#[test]
fn rate_limit_switches_only_to_revalidated_free_model() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let failure = FailureClassification::from_category(FailureCategory::RateLimited);
    let journal = ToolExecutionJournal::new(4).unwrap();
    let budget = RecoveryBudget {
        max_retries: 1,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: Default::default(),
    };
    let decision = decide_recovery(RecoveryInput {
        task_id: &task,
        attempt_id: &attempt,
        failure: &failure,
        checkpoint: Some(&checkpoint(&task, &attempt)),
        journal: &journal,
        cancellation: CancellationState::NotRequested,
        routing: &routing(),
        budget: &budget,
        reconciliation: None,
    });
    assert_eq!(decision, RecoveryDecision::SwitchToEligibleModel("model-replacement".to_string()));
}

#[test]
fn unknown_outcome_requires_reconciliation_before_recovery() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let action = ActionId::new("action-1").unwrap();
    let mut journal = ToolExecutionJournal::new(4).unwrap();
    journal
        .record(ToolActionRecord::planned(
            action.clone(),
            task.clone(),
            attempt.clone(),
            ToolEffect::TerminalExecution,
            1,
        ))
        .unwrap();
    journal
        .transition(&action, &task, &attempt, JournalStatus::Started)
        .unwrap();
    let failure = FailureClassification::from_category(FailureCategory::Timeout);
    let budget = RecoveryBudget {
        max_retries: 2,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: Default::default(),
    };
    let decision = decide_recovery(RecoveryInput {
        task_id: &task,
        attempt_id: &attempt,
        failure: &failure,
        checkpoint: Some(&checkpoint(&task, &attempt)),
        journal: &journal,
        cancellation: CancellationState::NotRequested,
        routing: &routing(),
        budget: &budget,
        reconciliation: None,
    });
    assert_eq!(decision, RecoveryDecision::RequireOutcomeReconciliation);
}

#[test]
fn cancellation_pending_does_not_release_recovery_slot() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let failure = FailureClassification::from_category(FailureCategory::ProviderUnavailable);
    let journal = ToolExecutionJournal::new(2).unwrap();
    let budget = RecoveryBudget {
        max_retries: 1,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: Default::default(),
    };
    let decision = decide_recovery(RecoveryInput {
        task_id: &task,
        attempt_id: &attempt,
        failure: &failure,
        checkpoint: Some(&checkpoint(&task, &attempt)),
        journal: &journal,
        cancellation: CancellationState::Pending,
        routing: &routing(),
        budget: &budget,
        reconciliation: None,
    });
    assert_eq!(decision, RecoveryDecision::WaitForUser);
}

#[test]
fn zero_cost_lock_blocks_paid_replacement() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let failure = FailureClassification::from_category(FailureCategory::QuotaExhausted);
    let journal = ToolExecutionJournal::new(2).unwrap();
    let mut policy = routing();
    policy.replacement_model.as_mut().unwrap().cost = CostEligibility::Paid;
    let budget = RecoveryBudget {
        max_retries: 1,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: Default::default(),
    };
    let decision = decide_recovery(RecoveryInput {
        task_id: &task,
        attempt_id: &attempt,
        failure: &failure,
        checkpoint: Some(&checkpoint(&task, &attempt)),
        journal: &journal,
        cancellation: CancellationState::NotRequested,
        routing: &policy,
        budget: &budget,
        reconciliation: None,
    });
    assert_eq!(decision, RecoveryDecision::WaitForQuota);
}

#[test]
fn failure_classification_does_not_assume_every_failure_is_retryable() {
    let auth = FailureClassification::from_category(FailureCategory::AuthenticationFailure);
    assert_eq!(auth.retryability, orbit_agent::Retryability::NotRetryable);
    assert_eq!(auth.recovery_safety, RecoverySafety::Blocked);
}

#[test]
fn reconciliation_must_match_action_identity() {
    let task = LogicalTaskId::new("task-1").unwrap();
    let attempt = ExecutionAttemptId::new("attempt-1").unwrap();
    let action = ActionId::new("action-1").unwrap();
    let stale_action = ActionId::new("action-stale").unwrap();
    let mut journal = ToolExecutionJournal::new(2).unwrap();
    journal
        .record(ToolActionRecord::planned(
            action.clone(),
            task.clone(),
            attempt.clone(),
            ToolEffect::ExternalSideEffect,
            1,
        ))
        .unwrap();
    journal
        .transition(&action, &task, &attempt, JournalStatus::Started)
        .unwrap();
    let failure = FailureClassification::from_category(FailureCategory::Timeout);
    let evidence = orbit_agent::ReconciliationEvidence {
        action_id: stale_action,
        task_id: task.clone(),
        attempt_id: attempt.clone(),
        outcome: orbit_agent::ReconciledOutcome::NoSideEffect,
    };
    let budget = RecoveryBudget {
        max_retries: 1,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: Default::default(),
    };
    let decision = decide_recovery(RecoveryInput {
        task_id: &task,
        attempt_id: &attempt,
        failure: &failure,
        checkpoint: Some(&checkpoint(&task, &attempt)),
        journal: &journal,
        cancellation: CancellationState::NotRequested,
        routing: &routing(),
        budget: &budget,
        reconciliation: Some(&evidence),
    });
    assert_eq!(decision, RecoveryDecision::RequireOutcomeReconciliation);
}
