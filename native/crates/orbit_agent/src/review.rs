use crate::checkpoint::{ActionId, ExecutionAttemptId};
use orbit_tasks::TaskId;
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeOrigin {
    Agent,
    User,
    External,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewDisposition {
    Pending,
    Accepted,
    Rejected,
    Conflict,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangeRecord {
    pub id: u64,
    pub session_id: u64,
    pub turn_id: u64,
    pub task_id: TaskId,
    pub attempt_id: ExecutionAttemptId,
    pub action_id: ActionId,
    pub kind: ChangeKind,
    pub origin: ChangeOrigin,
    pub disposition: ReviewDisposition,
    pub path: String,
    pub secondary_path: Option<String>,
    pub original_content: Option<String>,
    pub original_revision: Option<String>,
    pub resulting_revision: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReviewError {
    CapacityExceeded,
    MissingChange,
}

impl std::fmt::Display for ReviewError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CapacityExceeded => formatter.write_str("review change capacity exceeded"),
            Self::MissingChange => formatter.write_str("review change not found"),
        }
    }
}

impl std::error::Error for ReviewError {}

#[derive(Clone, Debug)]
pub struct ReviewLedger {
    capacity: usize,
    next_id: u64,
    entries: VecDeque<ChangeRecord>,
}

impl ReviewLedger {
    pub fn new(capacity: usize) -> Result<Self, ReviewError> {
        if capacity == 0 {
            return Err(ReviewError::CapacityExceeded);
        }
        Ok(Self {
            capacity,
            next_id: 0,
            entries: VecDeque::new(),
        })
    }

    pub fn record(&mut self, mut change: ChangeRecord) -> Result<u64, ReviewError> {
        if self.entries.len() >= self.capacity {
            return Err(ReviewError::CapacityExceeded);
        }
        change.id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or(ReviewError::CapacityExceeded)?;
        let id = change.id;
        self.entries.push_back(change);
        Ok(id)
    }

    pub fn get(&self, id: u64) -> Result<&ChangeRecord, ReviewError> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or(ReviewError::MissingChange)
    }

    pub fn entries(&self) -> impl Iterator<Item = &ChangeRecord> {
        self.entries.iter()
    }

    pub fn set_disposition(
        &mut self,
        id: u64,
        disposition: ReviewDisposition,
    ) -> Result<ChangeRecord, ReviewError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or(ReviewError::MissingChange)?;
        entry.disposition = disposition;
        Ok(entry.clone())
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}
