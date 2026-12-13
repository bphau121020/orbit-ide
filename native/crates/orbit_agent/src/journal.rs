use crate::checkpoint::{ActionId, ExecutionAttemptId, LogicalTaskId};
use std::collections::VecDeque;
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolEffect {
    ReadOnly,
    FileMutation,
    TerminalExecution,
    ExternalSideEffect,
    UnknownEffect,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JournalStatus {
    Planned,
    Started,
    ConfirmedSuccess,
    ConfirmedFailure,
    Cancelled,
    OutcomeUnknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolActionRecord {
    pub action_id: ActionId,
    pub task_id: LogicalTaskId,
    pub attempt_id: ExecutionAttemptId,
    pub effect: ToolEffect,
    pub status: JournalStatus,
    pub sequence: u64,
    pub partial_side_effect_possible: bool,
}

impl ToolActionRecord {
    pub fn planned(
        action_id: ActionId,
        task_id: LogicalTaskId,
        attempt_id: ExecutionAttemptId,
        effect: ToolEffect,
        sequence: u64,
    ) -> Self {
        Self {
            action_id,
            task_id,
            attempt_id,
            effect,
            status: JournalStatus::Planned,
            sequence,
            partial_side_effect_possible: false,
        }
    }

    pub fn with_partial_side_effect(mut self, possible: bool) -> Self {
        self.partial_side_effect_possible = possible;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JournalError {
    CapacityExceeded {
        capacity: usize,
    },
    DuplicateAction,
    MissingAction,
    IdentityMismatch,
    InvalidTransition {
        from: JournalStatus,
        to: JournalStatus,
    },
    NonMonotonicSequence,
}

impl fmt::Display for JournalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { capacity } => {
                write!(formatter, "journal capacity exceeded: {capacity}")
            }
            Self::DuplicateAction => formatter.write_str("duplicate tool action"),
            Self::MissingAction => formatter.write_str("tool action not found"),
            Self::IdentityMismatch => formatter.write_str("tool action identity mismatch"),
            Self::InvalidTransition { from, to } => {
                write!(formatter, "invalid journal transition: {from:?} -> {to:?}")
            }
            Self::NonMonotonicSequence => formatter.write_str("journal sequence is not monotonic"),
        }
    }
}

pub struct ToolExecutionJournal {
    capacity: usize,
    entries: VecDeque<ToolActionRecord>,
}

impl ToolExecutionJournal {
    pub fn new(capacity: usize) -> Result<Self, JournalError> {
        if capacity == 0 {
            return Err(JournalError::CapacityExceeded { capacity });
        }
        Ok(Self {
            capacity,
            entries: VecDeque::new(),
        })
    }

    pub fn record(&mut self, record: ToolActionRecord) -> Result<(), JournalError> {
        if self.entries.len() >= self.capacity {
            return Err(JournalError::CapacityExceeded {
                capacity: self.capacity,
            });
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.action_id == record.action_id)
        {
            return Err(JournalError::DuplicateAction);
        }
        if self
            .entries
            .back()
            .is_some_and(|entry| record.sequence <= entry.sequence)
        {
            return Err(JournalError::NonMonotonicSequence);
        }
        self.entries.push_back(record);
        Ok(())
    }

    pub fn restore(&mut self, record: ToolActionRecord) -> Result<(), JournalError> {
        self.record(record)
    }

    pub fn transition(
        &mut self,
        action_id: &ActionId,
        task_id: &LogicalTaskId,
        attempt_id: &ExecutionAttemptId,
        next: JournalStatus,
    ) -> Result<(), JournalError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| &entry.action_id == action_id)
            .ok_or(JournalError::MissingAction)?;
        if &entry.task_id != task_id || &entry.attempt_id != attempt_id {
            return Err(JournalError::IdentityMismatch);
        }
        if !valid_transition(&entry.status, &next) {
            return Err(JournalError::InvalidTransition {
                from: entry.status.clone(),
                to: next,
            });
        }
        entry.status = next;
        Ok(())
    }

    pub fn has_unresolved(&self, task_id: &LogicalTaskId, attempt_id: &ExecutionAttemptId) -> bool {
        self.entries.iter().any(|entry| {
            &entry.task_id == task_id
                && &entry.attempt_id == attempt_id
                && matches!(
                    entry.status,
                    JournalStatus::Started | JournalStatus::OutcomeUnknown
                )
        })
    }

    pub fn has_possible_partial_failure(
        &self,
        task_id: &LogicalTaskId,
        attempt_id: &ExecutionAttemptId,
    ) -> bool {
        self.entries.iter().any(|entry| {
            &entry.task_id == task_id
                && &entry.attempt_id == attempt_id
                && entry.status == JournalStatus::ConfirmedFailure
                && (entry.partial_side_effect_possible || entry.effect != ToolEffect::ReadOnly)
        })
    }

    pub fn unresolved_actions(
        &self,
        task_id: &LogicalTaskId,
        attempt_id: &ExecutionAttemptId,
    ) -> Vec<ActionId> {
        self.entries
            .iter()
            .filter(|entry| {
                &entry.task_id == task_id
                    && &entry.attempt_id == attempt_id
                    && matches!(
                        entry.status,
                        JournalStatus::Started | JournalStatus::OutcomeUnknown
                    )
            })
            .map(|entry| entry.action_id.clone())
            .collect()
    }

    pub fn entries(&self) -> impl Iterator<Item = &ToolActionRecord> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

fn valid_transition(from: &JournalStatus, to: &JournalStatus) -> bool {
    matches!(
        (from, to),
        (JournalStatus::Planned, JournalStatus::Started)
            | (JournalStatus::Planned, JournalStatus::Cancelled)
            | (JournalStatus::Started, JournalStatus::ConfirmedSuccess)
            | (JournalStatus::Started, JournalStatus::ConfirmedFailure)
            | (JournalStatus::Started, JournalStatus::Cancelled)
            | (JournalStatus::Started, JournalStatus::OutcomeUnknown)
    )
}
