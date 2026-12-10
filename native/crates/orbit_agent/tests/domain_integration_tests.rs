use orbit_agent::{
    ActionId, CheckpointId, CheckpointLedger, CheckpointMetadata, ContextBudgetMetadata,
    DomainCoordinator, DomainRecoveryDecision, FailureCategory, FailureClassification,
    JournalStatus, ModelRequestRef, ProgressSummary, RecoveryBudget, RecoverySafetyState,
    SessionRef, ToolActionRecord, ToolEffect, ToolExecutionJournal,
};
use orbit_models::{
    AccessState, Availability, CostClassification, EvidenceFreshness, ModelKey, ModelRecord,
    ProviderId, ProviderTerms, QuotaObservation, QuotaScope, QuotaState, QuotaWindowKind,
    RoutingRequest, RoutingState, UnknownQuotaPolicy,
};
use orbit_tasks::{CancellationState, ProjectId, TaskId, TaskSpec, TaskState};
use std::collections::BTreeSet;

fn model(provider: ProviderId, name: &str, cost: CostClassification) -> ModelRecord {
    ModelRecord {
        key: ModelKey::new(provider, name).unwrap(),
        display_name: name.to_owned(),
        capabilities: BTreeSet::new(),
        context_limit: Some(8_192),
        output_limit: Some(1_024),
        access: AccessState::Authorized,
        provider_terms: ProviderTerms::Allowed,
        availability: Availability::Available,
        cost,
        cost_freshness: EvidenceFreshness::Fresh,
        benchmark: None,
        metadata_freshness: EvidenceFreshness::Fresh,
        metadata_provenance: "synthetic".to_owned(),
    }
}

fn request(now_ms: u64) -> RoutingRequest {
    RoutingRequest {
        now_ms,
        ..RoutingRequest::default()
    }
}

fn task(id: u64) -> TaskSpec {
    TaskSpec::new(TaskId(id), ProjectId(1), format!("task-{id}"), "recover").unwrap()
}

fn budget(retries: u32, failovers: u32) -> RecoveryBudget {
    RecoveryBudget {
        max_retries: retries,
        retries_used: 0,
        max_failovers: failovers,
        failovers_used: 0,
        excluded_models: BTreeSet::new(),
    }
}

fn setup(budget: RecoveryBudget, two_models: bool) -> DomainCoordinator {
    let mut coordinator = DomainCoordinator::new(8, 4, 8, budget);
    coordinator
        .register_model(model(
            ProviderId::Groq,
            "current",
            CostClassification::VerifiedFree,
        ))
        .unwrap();
    if two_models {
        coordinator
            .register_model(model(
                ProviderId::OpenCodeGo,
                "replacement",
                CostClassification::VerifiedFree,
            ))
            .unwrap();
    }
    coordinator.create_task(task(1), 1).unwrap();
    coordinator.start_task(TaskId(1), 2).unwrap();
    coordinator.select_model(&request(2)).unwrap();
    coordinator
}

fn binding(coordinator: &DomainCoordinator) -> orbit_agent::RecoveryBinding {
    coordinator.active_binding().unwrap()
}

fn checkpoint(binding: &orbit_agent::RecoveryBinding) -> CheckpointMetadata {
    CheckpointMetadata {
        checkpoint_id: CheckpointId::new("checkpoint-1").unwrap(),
        task_id: binding.task_id,
        attempt_id: binding.attempt,
        session_ref: SessionRef::new("session-1").unwrap(),
        model_request_ref: Some(ModelRequestRef::new("request-1").unwrap()),
        sequence: 1,
        created_at_unix_seconds: 1,
        completed_actions: Vec::new(),
        pending_actions: Vec::new(),
        task_objective: "recover task".to_owned(),
        progress: ProgressSummary::empty(),
        relevant_files: Vec::new(),
        context_budget: ContextBudgetMetadata {
            input_tokens: Some(100),
            output_tokens: Some(20),
            context_window: Some(1_000),
            remaining_tokens: Some(880),
        },
        recovery_safety: RecoverySafetyState::ReadyToResume,
    }
}

fn journal() -> ToolExecutionJournal {
    ToolExecutionJournal::new(8).unwrap()
}

fn failure(category: FailureCategory) -> FailureClassification {
    FailureClassification::from_category(category)
}

fn quota(
    key: &ModelKey,
    state: QuotaState,
    remaining: Option<u64>,
    observed_at_ms: u64,
) -> QuotaObservation {
    QuotaObservation {
        scope: QuotaScope::Model(key.clone()),
        window: QuotaWindowKind::PerMinute,
        request_limit: Some(1),
        token_limit: Some(1_000),
        remaining_requests: remaining,
        remaining_tokens: remaining.map(|value| value * 100),
        reset_at_ms: Some(10_000),
        observed_at_ms,
        freshness: EvidenceFreshness::Fresh,
        state,
        provenance: "synthetic".to_owned(),
    }
}

#[test]
fn eligible_task_starts_with_one_active_slot() {
    let coordinator = setup(budget(1, 1), false);
    let binding = binding(&coordinator);
    assert_eq!(binding.task_id, TaskId(1));
    assert_eq!(
        coordinator.snapshot(TaskId(1)).unwrap().state,
        TaskState::Running
    );
}

#[test]
fn router_selects_actual_zero_cost_model() {
    let coordinator = setup(budget(1, 1), false);
    let decision = coordinator.route(&request(2));
    assert_eq!(decision.state, RoutingState::Selected);
    assert!(decision.selected.is_some());
}

#[test]
fn exhausted_quota_keeps_active_slot() {
    let mut coordinator = setup(budget(1, 1), true);
    let current = binding(&coordinator).model.unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    coordinator.begin_quota_wait(4).unwrap();
    let snapshot = coordinator.snapshot(TaskId(1)).unwrap();
    assert_eq!(snapshot.state, TaskState::WaitingQuota);
    assert!(coordinator.active_binding().is_some());
}

#[test]
fn valid_checkpoint_and_journal_permit_model_switch() {
    let mut coordinator = setup(budget(1, 1), true);
    let current = binding(&coordinator).model.unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint(&binding(&coordinator))),
            &journal(),
            &request(4),
        )
        .unwrap();
    assert!(matches!(
        decision,
        DomainRecoveryDecision::SwitchModel { .. }
    ));
}

#[test]
fn model_switch_preserves_task_and_execution_attempt_identity() {
    let mut coordinator = setup(budget(1, 1), true);
    let before = binding(&coordinator);
    let current = before.model.clone().unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint(&before)),
            &journal(),
            &request(4),
        )
        .unwrap();
    let after = coordinator
        .accept_transition(&decision, &request(4))
        .unwrap();
    assert_eq!(after.task_id, before.task_id);
    assert_eq!(after.attempt, before.attempt);
    assert_ne!(after.network_attempt, before.network_attempt);
}

#[test]
fn network_retry_changes_only_network_attempt_identity() {
    let mut coordinator = setup(budget(1, 0), false);
    let before = binding(&coordinator);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(3),
        )
        .unwrap();
    assert!(matches!(
        decision,
        DomainRecoveryDecision::RetryCurrentModel { .. }
    ));
    let after = coordinator
        .accept_transition(&decision, &request(3))
        .unwrap();
    assert_eq!(after.task_id, before.task_id);
    assert_eq!(after.attempt, before.attempt);
    assert_ne!(after.network_attempt, before.network_attempt);
}

#[test]
fn no_eligible_model_retains_quota_wait_decision() {
    let mut coordinator = setup(budget(1, 1), false);
    let current = binding(&coordinator).model.unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let before = binding(&coordinator);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint(&before)),
            &journal(),
            &request(4),
        )
        .unwrap();
    assert_eq!(decision, DomainRecoveryDecision::WaitForQuota);
}

#[test]
fn paid_and_unknown_candidates_cannot_bypass_zero_cost_lock() {
    let mut coordinator = DomainCoordinator::new(4, 2, 4, budget(1, 1));
    coordinator
        .register_model(model(ProviderId::Groq, "paid", CostClassification::Paid))
        .unwrap();
    coordinator
        .register_model(model(
            ProviderId::OpenCodeGo,
            "unknown",
            CostClassification::Unknown,
        ))
        .unwrap();
    let decision = coordinator.route(&request(1));
    assert!(decision.selected.is_none());
    assert!(decision.exclusions.iter().all(|exclusion| {
        matches!(
            exclusion.reason,
            orbit_models::ExclusionReason::CostBlocked(_)
                | orbit_models::ExclusionReason::CostEvidenceStale
        )
    }));
}

#[test]
fn stale_pricing_blocks_recovery_candidate() {
    let mut coordinator = DomainCoordinator::new(4, 2, 4, budget(1, 1));
    let mut record = model(ProviderId::Groq, "stale", CostClassification::VerifiedFree);
    record.cost_freshness = EvidenceFreshness::Stale;
    coordinator.register_model(record).unwrap();
    let decision = coordinator.route(&request(1));
    assert!(decision.selected.is_none());
    assert!(
        decision.exclusions.iter().any(|exclusion| {
            exclusion.reason == orbit_models::ExclusionReason::CostEvidenceStale
        })
    );
}

#[test]
fn approved_unknown_quota_cannot_bypass_preserved_exhaustion() {
    let mut coordinator = DomainCoordinator::new(4, 2, 4, budget(1, 1));
    let record = model(ProviderId::Groq, "quota", CostClassification::VerifiedFree);
    let key = record.key.clone();
    coordinator.register_model(record).unwrap();
    coordinator.update_quota(quota(&key, QuotaState::Exhausted, Some(0), 1));
    coordinator.update_quota(quota(&key, QuotaState::Unknown, None, 2));
    let mut route = request(2);
    route.unknown_quota_policy = UnknownQuotaPolicy::UserApproved;
    let decision = coordinator.route(&route);
    assert!(decision.selected.is_none());
    assert!(
        decision
            .exclusions
            .iter()
            .any(|exclusion| { exclusion.reason == orbit_models::ExclusionReason::QuotaExhausted })
    );
}

#[test]
fn stale_quota_signal_is_rejected() {
    let mut coordinator = setup(budget(1, 1), false);
    let old = coordinator.begin_quota_wait(3).unwrap();
    coordinator
        .revalidate_quota(
            old,
            &checkpoint(&binding(&coordinator)),
            &journal(),
            &request(4),
            4,
        )
        .unwrap();
    let current = coordinator.begin_quota_wait(5).unwrap();
    assert!(
        coordinator
            .revalidate_quota(
                old,
                &checkpoint(&binding(&coordinator)),
                &journal(),
                &request(6),
                6
            )
            .is_err()
    );
    assert!(coordinator.approve(current, 7).is_err());
}

#[test]
fn current_fresh_quota_evidence_permits_resume() {
    let mut coordinator = setup(budget(1, 1), false);
    let current = binding(&coordinator).model.unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Available, Some(1), 3));
    let token = coordinator.begin_quota_wait(4).unwrap();
    coordinator
        .revalidate_quota(
            token,
            &checkpoint(&binding(&coordinator)),
            &journal(),
            &request(4),
            5,
        )
        .unwrap();
    assert_eq!(
        coordinator.snapshot(TaskId(1)).unwrap().state,
        TaskState::Running
    );
}

#[test]
fn pending_approval_retains_active_slot() {
    let mut coordinator = setup(budget(1, 1), false);
    coordinator.begin_approval_wait(3).unwrap();
    assert_eq!(
        coordinator.snapshot(TaskId(1)).unwrap().state,
        TaskState::WaitingApproval
    );
    assert!(coordinator.active_binding().is_some());
}

#[test]
fn pending_cancellation_blocks_retry_and_failover() {
    let mut coordinator = setup(budget(1, 1), true);
    coordinator.request_cancellation(3).unwrap();
    let before = binding(&coordinator);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(4),
        )
        .unwrap();
    assert_eq!(decision, DomainRecoveryDecision::WaitForUser);
    assert_eq!(
        coordinator.snapshot(TaskId(1)).unwrap().cancellation,
        CancellationState::Requested
    );
}

#[test]
fn confirmed_completed_mutation_is_not_replayed() {
    let coordinator = setup(budget(1, 0), false);
    let before = binding(&coordinator);
    let action = ActionId::new("mutation-1").unwrap();
    let mut journal = journal();
    journal
        .record(ToolActionRecord::planned(
            action.clone(),
            before.task_id,
            before.attempt,
            ToolEffect::FileMutation,
            1,
        ))
        .unwrap();
    journal
        .transition(
            &action,
            &before.task_id,
            &before.attempt,
            JournalStatus::Started,
        )
        .unwrap();
    journal
        .transition(
            &action,
            &before.task_id,
            &before.attempt,
            JournalStatus::ConfirmedSuccess,
        )
        .unwrap();
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal,
            &request(3),
        )
        .unwrap();
    assert!(!matches!(
        decision,
        DomainRecoveryDecision::RequireOutcomeReconciliation
    ));
}

#[test]
fn unknown_tool_outcome_requires_reconciliation() {
    let coordinator = setup(budget(1, 1), false);
    let before = binding(&coordinator);
    let action = ActionId::new("tool-1").unwrap();
    let mut journal = journal();
    journal
        .record(ToolActionRecord::planned(
            action.clone(),
            before.task_id,
            before.attempt,
            ToolEffect::UnknownEffect,
            1,
        ))
        .unwrap();
    journal
        .transition(
            &action,
            &before.task_id,
            &before.attempt,
            JournalStatus::Started,
        )
        .unwrap();
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::UnknownExecutionOutcome),
            Some(&checkpoint(&before)),
            &journal,
            &request(3),
        )
        .unwrap();
    assert_eq!(
        decision,
        DomainRecoveryDecision::RequireOutcomeReconciliation
    );
}

#[test]
fn partial_side_effect_blocks_unsafe_continuation() {
    let coordinator = setup(budget(1, 1), false);
    let before = binding(&coordinator);
    let action = ActionId::new("partial-1").unwrap();
    let mut journal = journal();
    journal
        .record(
            ToolActionRecord::planned(
                action.clone(),
                before.task_id,
                before.attempt,
                ToolEffect::ExternalSideEffect,
                1,
            )
            .with_partial_side_effect(true),
        )
        .unwrap();
    journal
        .transition(
            &action,
            &before.task_id,
            &before.attempt,
            JournalStatus::Started,
        )
        .unwrap();
    journal
        .transition(
            &action,
            &before.task_id,
            &before.attempt,
            JournalStatus::ConfirmedFailure,
        )
        .unwrap();
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal,
            &request(3),
        )
        .unwrap();
    assert_eq!(
        decision,
        DomainRecoveryDecision::RequireOutcomeReconciliation
    );
}

#[test]
fn mismatched_checkpoint_identity_is_rejected() {
    let coordinator = setup(budget(1, 1), false);
    let before = binding(&coordinator);
    let mut stale = checkpoint(&before);
    stale.task_id = TaskId(99);
    assert!(matches!(
        coordinator.evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&stale),
            &journal(),
            &request(3),
        ),
        Err(orbit_agent::DomainError::StaleCheckpoint)
    ));
}

#[test]
fn stale_recovery_decision_is_rejected() {
    let mut coordinator = setup(budget(2, 0), false);
    let before = binding(&coordinator);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(3),
        )
        .unwrap();
    coordinator
        .accept_transition(&decision, &request(3))
        .unwrap();
    assert!(matches!(
        coordinator.accept_transition(&decision, &request(4)),
        Err(orbit_agent::DomainError::StaleRecoveryDecision)
    ));
}

#[test]
fn exhausted_budget_returns_safe_terminal_decision() {
    let coordinator = setup(budget(0, 0), false);
    let before = binding(&coordinator);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(3),
        )
        .unwrap();
    assert_eq!(decision, DomainRecoveryDecision::FailTask);
}

#[test]
fn excluded_model_is_not_selected_in_same_sequence() {
    let mut coordinator = setup(budget(1, 1), true);
    let before = binding(&coordinator);
    let current = before.model.clone().unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint(&before)),
            &journal(),
            &request(4),
        )
        .unwrap();
    coordinator
        .accept_transition(&decision, &request(4))
        .unwrap();
    let next = coordinator.route(&request(5)).selected.unwrap();
    assert_ne!(next, current);
}

#[test]
fn pure_decision_evaluation_does_not_consume_budget() {
    let coordinator = setup(budget(2, 1), false);
    let before = binding(&coordinator);
    let _ = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(3),
        )
        .unwrap();
    let _ = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::ProviderUnavailable),
            Some(&checkpoint(&before)),
            &journal(),
            &request(3),
        )
        .unwrap();
    assert_eq!(coordinator.budget().retries_used, 0);
    assert_eq!(coordinator.budget().failovers_used, 0);
}

#[test]
fn failed_coordination_does_not_consume_budget_or_change_binding() {
    let mut coordinator = setup(budget(1, 1), true);
    let before = binding(&coordinator);
    let current = before.model.clone().unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint(&before)),
            &journal(),
            &request(4),
        )
        .unwrap();
    let invalid = request(4);
    let mut invalid = invalid;
    invalid.input_tokens = u64::MAX;
    assert!(coordinator.accept_transition(&decision, &invalid).is_err());
    assert_eq!(coordinator.active_binding(), Some(before));
    assert_eq!(coordinator.budget().failovers_used, 0);
}

#[test]
fn verified_completion_releases_active_slot() {
    let mut coordinator = setup(budget(1, 1), false);
    coordinator.complete(3).unwrap();
    assert!(coordinator.active_binding().is_none());
    assert_eq!(
        coordinator.snapshot(TaskId(1)).unwrap().state,
        TaskState::Completed
    );
}

#[test]
fn dependent_task_waits_until_verified_completion() {
    let mut coordinator = DomainCoordinator::new(8, 4, 2, budget(1, 1));
    coordinator.create_task(task(1), 1).unwrap();
    let mut dependent = task(2);
    dependent.dependencies.push(TaskId(1));
    coordinator.create_task(dependent, 1).unwrap();
    coordinator.start_next(2).unwrap();
    coordinator.complete(3).unwrap();
    let next = coordinator.start_next(4).unwrap().unwrap();
    assert_eq!(next.task_id, TaskId(2));
}

#[test]
fn restart_without_durable_evidence_does_not_authorize_resume() {
    let coordinator = setup(budget(1, 1), false);
    let checkpoint = checkpoint(&binding(&coordinator));
    assert!(!DomainCoordinator::can_restart_resume(
        Some(&checkpoint),
        false
    ));
    assert!(!DomainCoordinator::can_restart_resume(None, true));
}

#[test]
fn capacity_exceeded_does_not_drop_unresolved_evidence() {
    let coordinator = setup(budget(1, 1), false);
    let before = binding(&coordinator);
    let checkpoint = CheckpointMetadata {
        checkpoint_id: CheckpointId::new("checkpoint-1").unwrap(),
        task_id: before.task_id,
        attempt_id: before.attempt,
        session_ref: SessionRef::new("session-1").unwrap(),
        model_request_ref: None,
        sequence: 1,
        created_at_unix_seconds: 1,
        completed_actions: Vec::new(),
        pending_actions: Vec::new(),
        task_objective: "recover".to_owned(),
        progress: ProgressSummary::empty(),
        relevant_files: Vec::new(),
        context_budget: ContextBudgetMetadata {
            input_tokens: None,
            output_tokens: None,
            context_window: None,
            remaining_tokens: None,
        },
        recovery_safety: RecoverySafetyState::ReadyToResume,
    };
    let mut ledger = CheckpointLedger::new(1).unwrap();
    ledger.insert(checkpoint.clone()).unwrap();
    assert!(ledger.insert(checkpoint).is_err());
    assert_eq!(ledger.len(), 1);
    let mut journal = ToolExecutionJournal::new(1).unwrap();
    journal
        .record(ToolActionRecord::planned(
            ActionId::new("action-1").unwrap(),
            before.task_id,
            before.attempt,
            ToolEffect::UnknownEffect,
            1,
        ))
        .unwrap();
    assert!(
        journal
            .record(ToolActionRecord::planned(
                ActionId::new("action-2").unwrap(),
                before.task_id,
                before.attempt,
                ToolEffect::UnknownEffect,
                2,
            ))
            .is_err()
    );
    assert_eq!(journal.len(), 1);
}

#[test]
fn end_to_end_synthetic_recovery_uses_all_domain_boundaries() {
    let mut coordinator = setup(budget(1, 1), true);
    let before = binding(&coordinator);
    let current = before.model.clone().unwrap();
    coordinator.update_quota(quota(&current, QuotaState::Exhausted, Some(0), 3));
    let checkpoint = checkpoint(&before);
    let decision = coordinator
        .evaluate_recovery(
            &failure(FailureCategory::QuotaExhausted),
            Some(&checkpoint),
            &journal(),
            &request(4),
        )
        .unwrap();
    let after = coordinator
        .accept_transition(&decision, &request(4))
        .unwrap();
    assert_eq!(after.task_id, before.task_id);
    assert_eq!(after.attempt, before.attempt);
    assert_ne!(after.model, Some(current));
    coordinator.complete(5).unwrap();
    assert!(coordinator.active_binding().is_none());
}
