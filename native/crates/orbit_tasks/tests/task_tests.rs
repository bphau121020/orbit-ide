use orbit_tasks::*;

fn spec(id: u64) -> TaskSpec {
    TaskSpec::new(
        TaskId(id),
        ProjectId(1),
        format!("Task {id}"),
        "synthetic instruction",
    )
    .expect("valid fixture")
}

#[test]
fn create_duplicate_and_capacity_are_typed() {
    let mut queue = TaskQueue::new(1, 2);
    queue.create(spec(1), 1).unwrap();
    assert_eq!(
        queue.create(spec(1), 2),
        Err(TaskError::DuplicateTask(TaskId(1)))
    );
    assert_eq!(queue.create(spec(2), 2), Err(TaskError::CapacityExceeded));
}

#[test]
fn lifecycle_pause_resume_complete_and_terminal_is_stable() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let attempt = scheduler.start_next(2).unwrap().unwrap();
    scheduler.pause_active(3).unwrap();
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().state,
        TaskState::Paused
    );
    assert_eq!(scheduler.active_attempt(), Some(attempt));
    scheduler.resume_active(4).unwrap();
    scheduler.complete_active(5).unwrap();
    assert_eq!(scheduler.active_task(), None);
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().state,
        TaskState::Completed
    );
    assert!(scheduler.resume_active(6).is_err());
}

#[test]
fn priority_queue_order_and_stable_task_tiebreak_are_deterministic() {
    let mut scheduler = SequentialScheduler::new(8, 4);
    let mut normal = spec(1);
    normal.priority = TaskPriority::Normal;
    let mut high = spec(2);
    high.priority = TaskPriority::High;
    let mut same_a = spec(3);
    same_a.priority = TaskPriority::Normal;
    let mut same_b = spec(4);
    same_b.priority = TaskPriority::Normal;
    scheduler.create_task(normal, 1).unwrap();
    scheduler.create_task(high, 1).unwrap();
    scheduler.create_task(same_a, 1).unwrap();
    scheduler.create_task(same_b, 1).unwrap();
    assert_eq!(scheduler.start_next(2).unwrap().unwrap().task_id, TaskId(2));
    scheduler.complete_active(3).unwrap();
    assert_eq!(scheduler.start_next(4).unwrap().unwrap().task_id, TaskId(1));
}

#[test]
fn dependencies_reject_missing_duplicate_self_and_transitive_cycles() {
    let mut queue = TaskQueue::new(128, 4);
    let mut dependent = spec(2);
    dependent.dependencies.push(TaskId(99));
    assert_eq!(
        queue.create(dependent, 1),
        Err(TaskError::DependencyMissing(TaskId(99)))
    );
    let mut self_dependent = spec(3);
    self_dependent.dependencies.push(TaskId(3));
    assert_eq!(
        queue.create(self_dependent, 1),
        Err(TaskError::SelfDependency)
    );
    queue.create(spec(1), 1).unwrap();
    let mut duplicate = spec(4);
    duplicate.dependencies = vec![TaskId(1), TaskId(1)];
    assert_eq!(
        queue.create(duplicate, 1),
        Err(TaskError::DuplicateDependency(TaskId(4)))
    );
    for id in 2..=64 {
        queue.create(spec(id), id).unwrap();
        queue
            .add_dependency(TaskId(id), TaskId(id - 1), id)
            .unwrap();
    }
    assert_eq!(
        queue.add_dependency(TaskId(1), TaskId(64), 100),
        Err(TaskError::DependencyCycle)
    );
}

#[test]
fn completed_dependency_unlocks_and_failed_dependency_blocks() {
    let mut scheduler = SequentialScheduler::new(8, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let mut dependent = spec(2);
    dependent.dependencies.push(TaskId(1));
    scheduler.create_task(dependent, 1).unwrap();
    assert_eq!(scheduler.read_model().tasks[1].state, TaskState::Backlog);
    let first = scheduler.start_next(2).unwrap().unwrap();
    scheduler.complete_attempt(first, 3).unwrap();
    assert_eq!(scheduler.start_next(4).unwrap().unwrap().task_id, TaskId(2));
    scheduler
        .fail_active(FailureReason::ExecutionFailed, 5)
        .unwrap();
    let mut failing = spec(3);
    failing.dependencies.push(TaskId(2));
    scheduler.create_task(failing, 6).unwrap();
    scheduler.retry_task(TaskId(2), 7).unwrap();
    let retry_attempt = scheduler.start_next(8).unwrap().unwrap();
    scheduler
        .fail_attempt(retry_attempt, FailureReason::ExecutionFailed, 9)
        .unwrap();
    assert_eq!(
        scheduler.snapshot(TaskId(3)).unwrap().state,
        TaskState::Backlog
    );
    assert_eq!(
        scheduler.read_model().tasks[2].blocked_reason,
        Some(BlockedReason::DependencyFailed(TaskId(2)))
    );
}

#[test]
fn approval_quota_and_pause_retain_the_single_active_slot() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    scheduler.create_task(spec(2), 1).unwrap();
    scheduler.start_next(2).unwrap();
    let approval = scheduler.begin_approval_wait(3).unwrap();
    assert_eq!(scheduler.start_next(4), Err(TaskError::ActiveSlotOccupied));
    scheduler.approve(approval, 5).unwrap();
    let quota = scheduler.begin_quota_wait(6).unwrap();
    assert_eq!(scheduler.start_next(7), Err(TaskError::ActiveSlotOccupied));
    scheduler.quota_revalidated(quota, 8).unwrap();
    scheduler.pause_active(9).unwrap();
    assert_eq!(scheduler.start_next(10), Err(TaskError::ActiveSlotOccupied));
    scheduler.resume_active(11).unwrap();
    scheduler.complete_active(12).unwrap();
    assert_eq!(
        scheduler.start_next(13).unwrap().unwrap().task_id,
        TaskId(2)
    );
}

#[test]
fn stale_signals_and_attempt_events_are_rejected() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let attempt = scheduler.start_next(2).unwrap().unwrap();
    let approval = scheduler.begin_approval_wait(3).unwrap();
    let quota = scheduler.begin_quota_wait(4);
    assert!(quota.is_err());
    scheduler.approve(approval, 5).unwrap();
    let quota = scheduler.begin_quota_wait(6).unwrap();
    assert_eq!(
        scheduler.approve(quota, 7),
        Err(TaskError::ApprovalMismatch)
    );
    scheduler.quota_revalidated(quota, 8).unwrap();
    scheduler.complete_attempt(attempt, 9).unwrap();
    assert_eq!(
        scheduler.complete_attempt(attempt, 10),
        Err(TaskError::WrongAttempt(attempt))
    );
}

#[test]
fn cancellation_request_does_not_release_slot_and_confirmation_does() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    scheduler.create_task(spec(2), 1).unwrap();
    let attempt = scheduler.start_next(2).unwrap().unwrap();
    let token = scheduler.request_cancellation(3).unwrap();
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().cancellation,
        CancellationState::Requested
    );
    assert_eq!(scheduler.start_next(4), Err(TaskError::ActiveSlotOccupied));
    scheduler.confirm_cancellation(token, 5).unwrap();
    assert_eq!(scheduler.active_task(), None);
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().state,
        TaskState::Cancelled
    );
    assert_eq!(scheduler.start_next(6).unwrap().unwrap().task_id, TaskId(2));
    assert_eq!(attempt.task_id, TaskId(1));
}

#[test]
fn completion_before_cancellation_confirmation_wins_and_stale_confirm_is_rejected() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let attempt = scheduler.start_next(2).unwrap().unwrap();
    let cancellation = scheduler.request_cancellation(3).unwrap();
    scheduler.complete_active(4).unwrap();
    assert_eq!(
        scheduler.confirm_cancellation(cancellation, 5),
        Err(TaskError::WrongAttempt(attempt))
    );
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().state,
        TaskState::Completed
    );
}

#[test]
fn unknown_outcome_requires_bound_reconciliation_before_slot_release() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    scheduler.create_task(spec(2), 1).unwrap();
    let attempt = scheduler.start_next(2).unwrap().unwrap();
    let reconciliation = scheduler.mark_outcome_unknown(3).unwrap();
    assert_eq!(
        scheduler.snapshot(TaskId(1)).unwrap().reconciliation,
        ReconciliationStatus::Pending
    );
    assert_eq!(scheduler.start_next(4), Err(TaskError::ActiveSlotOccupied));
    scheduler
        .reconcile(reconciliation, ReconciliationOutcome::Unresolved, 5)
        .unwrap();
    assert_eq!(scheduler.active_attempt(), Some(attempt));
    let stale = ReconciliationToken {
        generation: reconciliation.generation + 1,
        ..reconciliation
    };
    assert_eq!(
        scheduler.reconcile(stale, ReconciliationOutcome::Completed, 6),
        Err(TaskError::ReconciliationMismatch)
    );
    scheduler
        .reconcile(reconciliation, ReconciliationOutcome::Completed, 7)
        .unwrap();
    assert_eq!(scheduler.active_task(), None);
    assert_eq!(scheduler.start_next(8).unwrap().unwrap().task_id, TaskId(2));
}

#[test]
fn retry_is_explicit_and_creates_a_new_attempt_without_erasing_history() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let first = scheduler.start_next(2).unwrap().unwrap();
    scheduler
        .fail_active(FailureReason::ProviderUnavailable, 3)
        .unwrap();
    scheduler.retry_task(TaskId(1), 4).unwrap();
    let second = scheduler.start_next(5).unwrap().unwrap();
    assert_eq!(first.sequence + 1, second.sequence);
    assert_eq!(scheduler.snapshot(TaskId(1)).unwrap().attempts.len(), 2);
}

#[test]
fn read_model_exposes_actions_reasons_counts_and_active_indicator() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    let mut blocked = spec(2);
    blocked.dependencies.push(TaskId(1));
    scheduler.create_task(blocked, 1).unwrap();
    let initial = scheduler.read_model();
    assert_eq!(initial.counts.get(&TaskState::Ready), Some(&1));
    assert_eq!(
        initial.tasks[1].blocked_reason,
        Some(BlockedReason::DependencyPending(TaskId(1)))
    );
    assert!(initial.tasks[0].actions.contains(&TaskAction::Start));
    scheduler.start_next(2).unwrap();
    let active = scheduler.read_model();
    assert_eq!(active.active_task, Some(TaskId(1)));
    assert!(active.tasks[0].active);
    assert!(
        active.tasks[0]
            .actions
            .contains(&TaskAction::RequestCancellation)
    );
}

#[test]
fn active_metadata_and_dependency_mutations_are_locked() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    scheduler.create_task(spec(2), 1).unwrap();
    scheduler.start_next(2).unwrap();
    assert_eq!(
        scheduler.update_task_metadata(TaskId(1), "changed", "changed", TaskPriority::High, 3),
        Err(TaskError::MetadataLocked)
    );
    assert_eq!(
        scheduler.add_dependency(TaskId(1), TaskId(2), 3),
        Err(TaskError::MetadataLocked)
    );
    assert_eq!(
        scheduler.queue().get(TaskId(1)).unwrap().state,
        TaskState::Running
    );
}

#[test]
fn inactive_task_can_be_cancelled_without_an_execution_attempt() {
    let mut scheduler = SequentialScheduler::new(4, 4);
    scheduler.create_task(spec(1), 1).unwrap();
    scheduler.create_task(spec(2), 1).unwrap();
    scheduler.cancel_task(TaskId(1), 2).unwrap();
    let snapshot = scheduler.snapshot(TaskId(1)).unwrap();
    assert_eq!(snapshot.state, TaskState::Cancelled);
    assert_eq!(snapshot.current_attempt, None);
    assert!(
        scheduler.read_model().tasks[0]
            .actions
            .contains(&TaskAction::Retry)
    );
}
