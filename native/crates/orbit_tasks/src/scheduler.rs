use crate::queue::{
    CancellationToken, QueueReadModel, ReconciliationOutcome, ReconciliationToken, SignalKind,
    SignalToken, TaskQueue,
};
use crate::task::{
    ExecutionAttemptId, FailureReason, TaskError, TaskId, TaskPriority, TaskSnapshot, TaskSpec,
};

#[derive(Clone, Debug)]
pub struct SequentialScheduler {
    queue: TaskQueue,
    active: Option<ExecutionAttemptId>,
}

impl SequentialScheduler {
    pub fn new(task_capacity: usize, attempt_history_capacity: usize) -> Self {
        Self {
            queue: TaskQueue::new(task_capacity, attempt_history_capacity),
            active: None,
        }
    }

    pub fn queue(&self) -> &TaskQueue {
        &self.queue
    }

    pub fn create_task(&mut self, spec: TaskSpec, now_ms: u64) -> Result<TaskSnapshot, TaskError> {
        self.queue.create(spec, now_ms)
    }

    pub fn update_task_metadata(
        &mut self,
        task_id: TaskId,
        title: impl Into<String>,
        instructions: impl Into<String>,
        priority: TaskPriority,
        now_ms: u64,
    ) -> Result<TaskSnapshot, TaskError> {
        self.queue
            .update_metadata(task_id, title, instructions, priority, now_ms)
    }

    pub fn set_queue_order(
        &mut self,
        task_id: TaskId,
        queue_order: u64,
        now_ms: u64,
    ) -> Result<TaskSnapshot, TaskError> {
        self.queue.set_queue_order(task_id, queue_order, now_ms)
    }

    pub fn add_dependency(
        &mut self,
        task_id: TaskId,
        dependency: TaskId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.queue.add_dependency(task_id, dependency, now_ms)
    }

    pub fn remove_dependency(
        &mut self,
        task_id: TaskId,
        dependency: TaskId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.queue.remove_dependency(task_id, dependency, now_ms)
    }

    pub fn start_next(&mut self, now_ms: u64) -> Result<Option<ExecutionAttemptId>, TaskError> {
        if self.active.is_some() {
            return Err(TaskError::ActiveSlotOccupied);
        }
        let Some(task_id) = self.queue.select_next_eligible(now_ms) else {
            return Ok(None);
        };
        self.start(task_id, now_ms).map(Some)
    }

    pub fn start(&mut self, task_id: TaskId, now_ms: u64) -> Result<ExecutionAttemptId, TaskError> {
        if self.active.is_some() {
            return Err(TaskError::ActiveSlotOccupied);
        }
        let attempt = self.queue.start(task_id, now_ms)?;
        self.active = Some(attempt);
        Ok(attempt)
    }

    pub fn active_attempt(&self) -> Option<ExecutionAttemptId> {
        self.active
    }

    pub fn active_task(&self) -> Option<TaskId> {
        self.active.map(|attempt| attempt.task_id)
    }

    pub fn pause_active(&mut self, now_ms: u64) -> Result<(), TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.pause(attempt, now_ms)
    }

    pub fn resume_active(&mut self, now_ms: u64) -> Result<(), TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.resume(attempt, now_ms)
    }

    pub fn begin_approval_wait(&mut self, now_ms: u64) -> Result<SignalToken, TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.begin_wait(attempt, SignalKind::Approval, now_ms)
    }

    pub fn approve(&mut self, token: SignalToken, now_ms: u64) -> Result<(), TaskError> {
        if token.kind != SignalKind::Approval {
            return Err(TaskError::ApprovalMismatch);
        }
        self.ensure_active(token.attempt)?;
        self.queue.accept_signal(token, now_ms)
    }

    pub fn begin_quota_wait(&mut self, now_ms: u64) -> Result<SignalToken, TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.begin_wait(attempt, SignalKind::Quota, now_ms)
    }

    pub fn quota_revalidated(&mut self, token: SignalToken, now_ms: u64) -> Result<(), TaskError> {
        if token.kind != SignalKind::Quota {
            return Err(TaskError::QuotaSignalMismatch);
        }
        self.ensure_active(token.attempt)?;
        self.queue.accept_signal(token, now_ms)
    }

    pub fn request_cancellation(&mut self, now_ms: u64) -> Result<CancellationToken, TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.request_cancellation(attempt, now_ms)
    }

    pub fn confirm_cancellation(
        &mut self,
        token: CancellationToken,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.ensure_active(token.attempt)?;
        self.queue.confirm_cancellation(token, now_ms)?;
        self.release_if_terminal(token.attempt.task_id)
    }

    pub fn complete_active(&mut self, now_ms: u64) -> Result<(), TaskError> {
        let attempt = self.require_active_attempt()?;
        self.complete_attempt(attempt, now_ms)
    }

    pub fn complete_attempt(
        &mut self,
        attempt: ExecutionAttemptId,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.ensure_active(attempt)?;
        self.queue.complete(attempt, now_ms)?;
        self.release_if_terminal(attempt.task_id)
    }

    pub fn fail_active(&mut self, reason: FailureReason, now_ms: u64) -> Result<(), TaskError> {
        let attempt = self.require_active_attempt()?;
        self.fail_attempt(attempt, reason, now_ms)
    }

    pub fn fail_attempt(
        &mut self,
        attempt: ExecutionAttemptId,
        reason: FailureReason,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.ensure_active(attempt)?;
        self.queue.fail(attempt, reason, now_ms)?;
        self.release_if_terminal(attempt.task_id)
    }

    pub fn mark_outcome_unknown(&mut self, now_ms: u64) -> Result<ReconciliationToken, TaskError> {
        let attempt = self.require_active_attempt()?;
        self.queue.mark_unknown(attempt, now_ms)
    }

    pub fn reconcile(
        &mut self,
        token: ReconciliationToken,
        outcome: ReconciliationOutcome,
        now_ms: u64,
    ) -> Result<(), TaskError> {
        self.ensure_active(token.attempt)?;
        self.queue.reconcile(token, outcome, now_ms)?;
        if outcome != ReconciliationOutcome::Unresolved {
            self.release_if_terminal(token.attempt.task_id)?;
        }
        Ok(())
    }

    pub fn retry_task(&mut self, task_id: TaskId, now_ms: u64) -> Result<(), TaskError> {
        if self.active_task() == Some(task_id) {
            return Err(TaskError::ActiveTask);
        }
        self.queue.retry(task_id, now_ms)
    }

    pub fn cancel_task(&mut self, task_id: TaskId, now_ms: u64) -> Result<(), TaskError> {
        if self.active_task() == Some(task_id) {
            return Err(TaskError::ActiveTask);
        }
        self.queue.cancel_inactive(task_id, now_ms)
    }

    pub fn snapshot(&self, task_id: TaskId) -> Result<TaskSnapshot, TaskError> {
        self.queue.task_snapshot(task_id)
    }

    pub fn read_model(&self) -> QueueReadModel {
        self.queue.read_model(self.active_task())
    }

    fn require_active_attempt(&self) -> Result<ExecutionAttemptId, TaskError> {
        self.active.ok_or(TaskError::NoActiveTask)
    }

    fn ensure_active(&self, attempt: ExecutionAttemptId) -> Result<(), TaskError> {
        if self.active == Some(attempt) {
            Ok(())
        } else {
            Err(TaskError::WrongAttempt(attempt))
        }
    }

    fn release_if_terminal(&mut self, task_id: TaskId) -> Result<(), TaskError> {
        let snapshot = self.queue.task_snapshot(task_id)?;
        if snapshot.state.is_terminal() {
            self.active = None;
        }
        Ok(())
    }
}
