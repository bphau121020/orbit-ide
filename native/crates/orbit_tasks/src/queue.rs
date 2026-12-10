use crate::task::{
    AttemptOutcome, CancellationState, ExecutionAttemptId, FailureReason, ReconciliationStatus,
    Task, TaskError, TaskId, TaskPriority, TaskSnapshot, TaskSpec, TaskState, WaitReason,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SignalKind {
    Approval,
    Quota,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SignalToken {
    pub task_id: TaskId,
    pub attempt: ExecutionAttemptId,
    pub generation: u64,
    pub kind: SignalKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CancellationToken {
    pub task_id: TaskId,
    pub attempt: ExecutionAttemptId,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReconciliationToken {
    pub task_id: TaskId,
    pub attempt: ExecutionAttemptId,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReconciliationOutcome {
    Completed,
    Failed,
    Cancelled,
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyStatus {
    Satisfied,
    Pending(TaskId),
    Failed(TaskId),
    Cancelled(TaskId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlockedReason {
    DependencyPending(TaskId),
    DependencyFailed(TaskId),
    DependencyCancelled(TaskId),
    Approval,
    Quota,
    CancellationPending,
    OutcomeReconciliation,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TaskAction {
    Start,
    Cancel,
    Pause,
    Resume,
    Approve,
    SignalQuota,
    RequestCancellation,
    ConfirmCancellation,
    Complete,
    Fail,
    Retry,
    Reconcile,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskReadModel {
    pub id: TaskId,
    pub title: String,
    pub priority: TaskPriority,
    pub queue_order: u64,
    pub queue_position: Option<usize>,
    pub state: TaskState,
    pub dependency_count: usize,
    pub completed_dependency_count: usize,
    pub blocked_reason: Option<BlockedReason>,
    pub actions: Vec<TaskAction>,
    pub active: bool,
    pub wait_reason: Option<WaitReason>,
    pub cancellation_pending: bool,
    pub reconciliation_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueReadModel {
    pub tasks: Vec<TaskReadModel>,
    pub counts: BTreeMap<TaskState, usize>,
    pub active_task: Option<TaskId>,
}

#[derive(Clone, Debug)]
pub struct TaskQueue {
    capacity: usize,
    attempt_history_capacity: usize,
    next_queue_order: u64,
    tasks: BTreeMap<TaskId, Task>,
}

impl TaskQueue {
    pub fn new(capacity: usize, attempt_history_capacity: usize) -> Self {
        Self {
            capacity,
            attempt_history_capacity,
            next_queue_order: 0,
            tasks: BTreeMap::new(),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    pub fn create(&mut self, spec: TaskSpec, now_ms: u64) -> Result<TaskSnapshot, TaskError> {
        if self.tasks.contains_key(&spec.id) {
            return Err(TaskError::DuplicateTask(spec.id));
        }
        if self.tasks.len() >= self.capacity {
            return Err(TaskError::CapacityExceeded);
        }
        for dependency in &spec.dependencies {
            if *dependency == spec.id {
                return Err(TaskError::SelfDependency);
            }
            if !self.tasks.contains_key(dependency) {
                return Err(TaskError::DependencyMissing(*dependency));
            }
        }
        if has_duplicate_dependencies(&spec.dependencies) {
            return Err(TaskError::DuplicateDependency(spec.id));
        }
        let queue_order = self.next_queue_order;
        self.next_queue_order = self
            .next_queue_order
            .checked_add(1)
            .ok_or(TaskError::CounterOverflow)?;
        let task_id = spec.id;
        let task = Task::from_spec(spec, queue_order, now_ms);
        self.tasks.insert(task.id, task);
        self.refresh_eligibility(now_ms);
        self.snapshot(task_id)
    }

    pub fn get(&self, id: TaskId) -> Result<TaskSnapshot, TaskError> {
        self.snapshot(id)
    }

    pub fn list(&self) -> Vec<TaskSnapshot> {
        let mut tasks: Vec<TaskSnapshot> = self.tasks.values().map(Task::snapshot).collect();
        tasks.sort_by_key(|task| (task.queue_order, task.id));
        tasks
    }

    pub fn update_metadata(
        &mut self,
        id: TaskId,
        title: impl Into<String>,
        instructions: impl Into<String>,
        priority: TaskPriority,
        now_ms: u64,
    ) -> Result<TaskSnapshot, TaskError> {
        let task = self.task_mut(id)?;
        if task.is_active() {
            return Err(TaskError::MetadataLocked);
        }
        let title = title.into();
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        task.title = title;
        task.instructions = instructions.into();
        task.priority = priority;
        task.updated_at_ms = now_ms;
        self.snapshot(id)
    }

    pub fn set_queue_order(
        &mut self,
        id: TaskId,
        queue_order: u64,
        now_ms: u64,
    ) -> Result<TaskSnapshot, TaskError> {
        let task = self.task_mut(id)?;
        if task.is_active() {
            return Err(TaskError::MetadataLocked);
        }
        task.queue_order = queue_order;
        task.updated_at_ms = now_ms;
        self.snapshot(id)
    }

    pub fn add_dependency(
        &mut self,
        id: TaskId,
        dependency: TaskId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        if id == dependency {
            return Err(TaskError::SelfDependency);
        }
        if !self.tasks.contains_key(&dependency) {
            return Err(TaskError::DependencyMissing(dependency));
        }
        let task = self.task(id)?;
        if task.is_active() {
            return Err(TaskError::MetadataLocked);
        }
        if task.dependencies.contains(&dependency) {
            return Err(TaskError::DuplicateDependency(dependency));
        }
        if self.would_cycle(id, dependency) {
            return Err(TaskError::DependencyCycle);
        }
        let task = self.task_mut(id)?;
        task.dependencies.insert(dependency);
        task.updated_at_ms = now_ms;
        self.refresh_eligibility(now_ms);
        Ok(())
    }

    pub fn remove_dependency(
        &mut self,
        id: TaskId,
        dependency: TaskId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_mut(id)?;
        if task.is_active() {
            return Err(TaskError::MetadataLocked);
        }
        if !task.dependencies.remove(&dependency) {
            return Err(TaskError::DependencyMissing(dependency));
        }
        task.updated_at_ms = now_ms;
        self.refresh_eligibility(now_ms);
        Ok(())
    }

    pub fn refresh_eligibility(&mut self, now_ms: u64) {
        let ids: Vec<TaskId> = self.tasks.keys().copied().collect();
        for id in ids {
            let status = self.dependency_status(id);
            if let Some(task) = self.tasks.get_mut(&id) {
                if matches!(task.state, TaskState::Backlog | TaskState::Ready) {
                    let next = if status == DependencyStatus::Satisfied {
                        TaskState::Ready
                    } else {
                        TaskState::Backlog
                    };
                    if task.state != next {
                        task.set_state(next, now_ms);
                    }
                }
            }
        }
    }

    pub fn dependency_status(&self, id: TaskId) -> DependencyStatus {
        let Some(task) = self.tasks.get(&id) else {
            return DependencyStatus::Pending(id);
        };
        for dependency in &task.dependencies {
            match self.tasks.get(dependency).map(|task| task.state) {
                Some(TaskState::Completed) => {}
                Some(TaskState::Failed) => return DependencyStatus::Failed(*dependency),
                Some(TaskState::Cancelled) => return DependencyStatus::Cancelled(*dependency),
                Some(_) | None => return DependencyStatus::Pending(*dependency),
            }
        }
        DependencyStatus::Satisfied
    }

    pub fn select_next_eligible(&mut self, now_ms: u64) -> Option<TaskId> {
        self.refresh_eligibility(now_ms);
        self.tasks
            .values()
            .filter(|task| task.state == TaskState::Ready)
            .max_by_key(|task| {
                (
                    task.priority,
                    std::cmp::Reverse(task.queue_order),
                    std::cmp::Reverse(task.id),
                )
            })
            .map(|task| task.id)
    }

    pub(crate) fn start(
        &mut self,
        id: TaskId,
        now_ms: u64,
    ) -> Result<ExecutionAttemptId, TaskError> {
        if self.dependency_status(id) != DependencyStatus::Satisfied {
            return Err(TaskError::DependencyBlocked(id));
        }
        let attempt_history_capacity = self.attempt_history_capacity;
        let task = self.task_mut(id)?;
        if task.state != TaskState::Ready {
            return Err(TaskError::InvalidTransition {
                from: task.state,
                to: TaskState::Running,
            });
        }
        let sequence = match task.attempts.back() {
            Some(attempt) => attempt
                .id
                .sequence
                .checked_add(1)
                .ok_or(TaskError::CounterOverflow)?,
            None => 1,
        };
        task.begin_attempt(sequence, now_ms, attempt_history_capacity)
    }

    pub(crate) fn pause(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if task.state != TaskState::Running || task.reconciliation == ReconciliationStatus::Pending
        {
            return Err(TaskError::InvalidOperation);
        }
        task.set_state(TaskState::Paused, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = AttemptOutcome::Paused;
        }
        Ok(())
    }

    pub(crate) fn resume(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if task.state != TaskState::Paused || task.reconciliation == ReconciliationStatus::Pending {
            return Err(TaskError::InvalidOperation);
        }
        task.wait_reason = None;
        task.set_state(TaskState::Running, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = AttemptOutcome::Running;
        }
        Ok(())
    }

    pub(crate) fn begin_wait(
        &mut self,
        attempt: ExecutionAttemptId,
        kind: SignalKind,
        now_ms: u64,
    ) -> Result<SignalToken, TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if task.state != TaskState::Running {
            return Err(TaskError::InvalidOperation);
        }
        task.wait_generation = task
            .wait_generation
            .checked_add(1)
            .ok_or(TaskError::CounterOverflow)?;
        task.wait_reason = Some(match kind {
            SignalKind::Approval => WaitReason::Approval,
            SignalKind::Quota => WaitReason::Quota,
        });
        task.set_state(
            match kind {
                SignalKind::Approval => TaskState::WaitingApproval,
                SignalKind::Quota => TaskState::WaitingQuota,
            },
            now_ms,
        );
        Ok(SignalToken {
            task_id: task.id,
            attempt,
            generation: task.wait_generation,
            kind,
        })
    }

    pub(crate) fn accept_signal(
        &mut self,
        token: SignalToken,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(token.attempt)?;
        if task.id != token.task_id || task.wait_generation != token.generation {
            return Err(match token.kind {
                SignalKind::Approval => TaskError::ApprovalMismatch,
                SignalKind::Quota => TaskError::QuotaSignalMismatch,
            });
        }
        let expected = match token.kind {
            SignalKind::Approval => (TaskState::WaitingApproval, WaitReason::Approval),
            SignalKind::Quota => (TaskState::WaitingQuota, WaitReason::Quota),
        };
        if task.state != expected.0 || task.wait_reason != Some(expected.1) {
            return Err(match token.kind {
                SignalKind::Approval => TaskError::ApprovalMismatch,
                SignalKind::Quota => TaskError::QuotaSignalMismatch,
            });
        }
        task.wait_reason = None;
        task.set_state(TaskState::Running, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = AttemptOutcome::Running;
        }
        Ok(())
    }

    pub(crate) fn request_cancellation(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<CancellationToken, TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if !task.state.holds_active_slot() {
            return Err(TaskError::InvalidOperation);
        }
        task.cancellation_generation = task
            .cancellation_generation
            .checked_add(1)
            .ok_or(TaskError::CounterOverflow)?;
        task.cancellation = CancellationState::Requested;
        task.wait_reason = Some(WaitReason::CancellationPending);
        task.updated_at_ms = now_ms;
        Ok(CancellationToken {
            task_id: task.id,
            attempt,
            generation: task.cancellation_generation,
        })
    }

    pub(crate) fn confirm_cancellation(
        &mut self,
        token: CancellationToken,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(token.attempt)?;
        if task.id != token.task_id
            || task.cancellation != CancellationState::Requested
            || task.cancellation_generation != token.generation
        {
            return Err(TaskError::CancellationNotPending);
        }
        task.cancellation = CancellationState::NotRequested;
        task.wait_reason = None;
        task.reconciliation = ReconciliationStatus::ConfirmedCancelled;
        task.set_state(TaskState::Cancelled, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = AttemptOutcome::Cancelled;
            record.finished_at_ms = Some(now_ms);
        }
        Ok(())
    }

    pub(crate) fn complete(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.finish_attempt(
            attempt,
            TaskState::Completed,
            AttemptOutcome::Completed,
            None,
            now_ms,
        )
    }

    pub(crate) fn fail(
        &mut self,
        attempt: ExecutionAttemptId,
        reason: FailureReason,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.finish_attempt(
            attempt,
            TaskState::Failed,
            AttemptOutcome::Failed,
            Some(reason),
            now_ms,
        )
    }

    fn finish_attempt(
        &mut self,
        attempt: ExecutionAttemptId,
        state: TaskState,
        outcome: AttemptOutcome,
        failure: Option<FailureReason>,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if task.reconciliation == ReconciliationStatus::Pending {
            return Err(TaskError::ReconciliationRequired);
        }
        if !task.state.holds_active_slot() {
            return Err(TaskError::StaleEvent);
        }
        task.cancellation = CancellationState::NotRequested;
        task.wait_reason = None;
        task.failure_reason = failure;
        task.reconciliation = match state {
            TaskState::Completed => ReconciliationStatus::ConfirmedCompleted,
            TaskState::Failed => ReconciliationStatus::ConfirmedFailed,
            _ => ReconciliationStatus::NotRequired,
        };
        task.set_state(state, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = outcome;
            record.failure = failure;
            record.finished_at_ms = Some(now_ms);
        }
        Ok(())
    }

    pub(crate) fn mark_unknown(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<ReconciliationToken, TaskError> {
        let task = self.task_for_attempt_mut(attempt)?;
        if !task.state.holds_active_slot() {
            return Err(TaskError::StaleEvent);
        }
        task.wait_generation = task
            .wait_generation
            .checked_add(1)
            .ok_or(TaskError::CounterOverflow)?;
        task.reconciliation = ReconciliationStatus::Pending;
        task.wait_reason = Some(WaitReason::OutcomeReconciliation);
        task.set_state(TaskState::Paused, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = AttemptOutcome::Unknown;
        }
        Ok(ReconciliationToken {
            task_id: task.id,
            attempt,
            generation: task.wait_generation,
        })
    }

    pub(crate) fn reconcile(
        &mut self,
        token: ReconciliationToken,
        outcome: ReconciliationOutcome,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        let task = self.task_for_attempt_mut(token.attempt)?;
        if task.id != token.task_id
            || task.reconciliation != ReconciliationStatus::Pending
            || task.wait_generation != token.generation
        {
            return Err(TaskError::ReconciliationMismatch);
        }
        let (state, attempt_outcome, status) = match outcome {
            ReconciliationOutcome::Completed => (
                TaskState::Completed,
                AttemptOutcome::Completed,
                ReconciliationStatus::ConfirmedCompleted,
            ),
            ReconciliationOutcome::Failed => (
                TaskState::Failed,
                AttemptOutcome::Failed,
                ReconciliationStatus::ConfirmedFailed,
            ),
            ReconciliationOutcome::Cancelled => (
                TaskState::Cancelled,
                AttemptOutcome::Cancelled,
                ReconciliationStatus::ConfirmedCancelled,
            ),
            ReconciliationOutcome::Unresolved => return Ok(()),
        };
        task.wait_reason = None;
        task.cancellation = CancellationState::NotRequested;
        task.reconciliation = status;
        task.set_state(state, now_ms);
        if let Some(record) = task.current_attempt_mut() {
            record.outcome = attempt_outcome;
            record.finished_at_ms = Some(now_ms);
        }
        Ok(())
    }

    pub(crate) fn retry(&mut self, id: TaskId, now_ms: u64) -> Result<(), TaskError> {
        let dependency_status = self.dependency_status(id);
        let task = self.task_mut(id)?;
        if !matches!(task.state, TaskState::Failed | TaskState::Cancelled) {
            return Err(TaskError::InvalidOperation);
        }
        task.failure_reason = None;
        task.reconciliation = ReconciliationStatus::NotRequired;
        task.cancellation = CancellationState::NotRequested;
        task.wait_reason = None;
        task.set_state(
            if dependency_status == DependencyStatus::Satisfied {
                TaskState::Ready
            } else {
                TaskState::Backlog
            },
            now_ms,
        );
        Ok(())
    }

    pub(crate) fn cancel_inactive(&mut self, id: TaskId, now_ms: u64) -> Result<(), TaskError> {
        let task = self.task_mut(id)?;
        if !matches!(task.state, TaskState::Backlog | TaskState::Ready) {
            return Err(TaskError::InvalidOperation);
        }
        task.wait_reason = None;
        task.cancellation = CancellationState::NotRequested;
        task.reconciliation = ReconciliationStatus::ConfirmedCancelled;
        task.set_state(TaskState::Cancelled, now_ms);
        Ok(())
    }

    pub(crate) fn task_snapshot(&self, id: TaskId) -> Result<TaskSnapshot, TaskError> {
        self.snapshot(id)
    }

    pub(crate) fn read_model(&self, active_task: Option<TaskId>) -> QueueReadModel {
        let mut ordered: Vec<&Task> = self.tasks.values().collect();
        ordered.sort_by_key(|task| (task.queue_order, task.id));
        let mut counts = BTreeMap::new();
        for task in &ordered {
            *counts.entry(task.state).or_insert(0) += 1;
        }
        let tasks = ordered
            .iter()
            .enumerate()
            .map(|(index, task)| {
                let completed_dependencies = task
                    .dependencies
                    .iter()
                    .filter(|dependency| {
                        self.tasks
                            .get(dependency)
                            .is_some_and(|dependency| dependency.state == TaskState::Completed)
                    })
                    .count();
                TaskReadModel {
                    id: task.id,
                    title: task.title.clone(),
                    priority: task.priority,
                    queue_order: task.queue_order,
                    queue_position: (task.state == TaskState::Ready).then_some(index),
                    state: task.state,
                    dependency_count: task.dependencies.len(),
                    completed_dependency_count: completed_dependencies,
                    blocked_reason: blocked_reason(self, task),
                    actions: available_actions(task, active_task),
                    active: active_task == Some(task.id),
                    wait_reason: task.wait_reason,
                    cancellation_pending: task.cancellation == CancellationState::Requested,
                    reconciliation_required: task.reconciliation == ReconciliationStatus::Pending,
                }
            })
            .collect();
        QueueReadModel {
            tasks,
            counts,
            active_task,
        }
    }

    fn would_cycle(&self, id: TaskId, dependency: TaskId) -> bool {
        let mut pending = vec![dependency];
        let mut visited = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if !visited.insert(current) {
                continue;
            }
            if current == id {
                return true;
            }
            if let Some(task) = self.tasks.get(&current) {
                pending.extend(task.dependencies.iter().copied());
            }
        }
        false
    }

    fn task(&self, id: TaskId) -> Result<&Task, TaskError> {
        self.tasks.get(&id).ok_or(TaskError::TaskNotFound(id))
    }

    fn task_mut(&mut self, id: TaskId) -> Result<&mut Task, TaskError> {
        self.tasks.get_mut(&id).ok_or(TaskError::TaskNotFound(id))
    }

    fn task_for_attempt_mut(
        &mut self,
        attempt: ExecutionAttemptId,
    ) -> Result<&mut Task, TaskError> {
        let task = self.task_mut(attempt.task_id)?;
        if !task.current_attempt_matches(attempt) {
            return Err(TaskError::WrongAttempt(attempt));
        }
        Ok(task)
    }

    fn snapshot(&self, id: TaskId) -> Result<TaskSnapshot, TaskError> {
        Ok(self.task(id)?.snapshot())
    }
}

fn has_duplicate_dependencies(dependencies: &[TaskId]) -> bool {
    let mut seen = BTreeSet::new();
    dependencies
        .iter()
        .any(|dependency| !seen.insert(*dependency))
}

fn blocked_reason(queue: &TaskQueue, task: &Task) -> Option<BlockedReason> {
    if task.wait_reason == Some(WaitReason::Approval) {
        return Some(BlockedReason::Approval);
    }
    if task.wait_reason == Some(WaitReason::Quota) {
        return Some(BlockedReason::Quota);
    }
    if task.cancellation == CancellationState::Requested {
        return Some(BlockedReason::CancellationPending);
    }
    if task.reconciliation == ReconciliationStatus::Pending {
        return Some(BlockedReason::OutcomeReconciliation);
    }
    match queue.dependency_status(task.id) {
        DependencyStatus::Satisfied => None,
        DependencyStatus::Pending(id) => Some(BlockedReason::DependencyPending(id)),
        DependencyStatus::Failed(id) => Some(BlockedReason::DependencyFailed(id)),
        DependencyStatus::Cancelled(id) => Some(BlockedReason::DependencyCancelled(id)),
    }
}

fn available_actions(task: &Task, active_task: Option<TaskId>) -> Vec<TaskAction> {
    let mut actions = Vec::new();
    match task.state {
        TaskState::Backlog => actions.push(TaskAction::Cancel),
        TaskState::Ready => {
            if active_task.is_none() {
                actions.push(TaskAction::Start);
            }
            actions.push(TaskAction::Cancel);
        }
        TaskState::Running => {
            actions.push(TaskAction::Pause);
            actions.push(TaskAction::RequestCancellation);
            actions.push(TaskAction::Complete);
            actions.push(TaskAction::Fail);
        }
        TaskState::WaitingApproval => actions.push(TaskAction::Approve),
        TaskState::WaitingQuota => actions.push(TaskAction::SignalQuota),
        TaskState::Paused => {
            if task.reconciliation == ReconciliationStatus::Pending {
                actions.push(TaskAction::Reconcile);
            } else {
                actions.push(TaskAction::Resume);
            }
        }
        TaskState::Failed | TaskState::Cancelled => actions.push(TaskAction::Retry),
        TaskState::Completed => {}
    }
    if task.cancellation == CancellationState::Requested {
        actions.push(TaskAction::ConfirmCancellation);
    }
    actions
}
