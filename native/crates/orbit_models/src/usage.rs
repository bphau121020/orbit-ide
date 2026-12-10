use crate::model::ModelKey;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub u64);
    };
}

id_type!(RequestId);
id_type!(AttemptId);
id_type!(EventId);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestLifecycle {
    Started,
    Streaming,
    Completed,
    Failed,
    Cancelled,
    RateLimited,
    QuotaExhausted,
}

impl RequestLifecycle {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Completed
                | Self::Failed
                | Self::Cancelled
                | Self::RateLimited
                | Self::QuotaExhausted
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenSource {
    Reported,
    Estimated,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UsageCompleteness {
    Partial,
    Final,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TokenUsage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
}

impl TokenUsage {
    pub fn effective_total(&self) -> Result<Option<u64>, UsageError> {
        if let Some(total) = self.total_tokens {
            return Ok(Some(total));
        }
        match (self.input_tokens, self.output_tokens) {
            (Some(input), Some(output)) => input
                .checked_add(output)
                .map(Some)
                .ok_or(UsageError::Overflow),
            _ => Ok(None),
        }
    }

    fn merge(&mut self, incoming: &Self) -> Result<(), UsageError> {
        if incoming.input_tokens.is_some() {
            self.input_tokens = incoming.input_tokens;
        }
        if incoming.output_tokens.is_some() {
            self.output_tokens = incoming.output_tokens;
        }
        if incoming.total_tokens.is_some() {
            self.total_tokens = incoming.total_tokens;
        }
        if incoming.cached_input_tokens.is_some() {
            self.cached_input_tokens = incoming.cached_input_tokens;
        }
        if incoming.reasoning_tokens.is_some() {
            self.reasoning_tokens = incoming.reasoning_tokens;
        }
        if self.total_tokens.is_none() {
            self.total_tokens = self.effective_total()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UsageEvent {
    pub event_id: EventId,
    pub request_id: RequestId,
    pub attempt_id: AttemptId,
    pub model: ModelKey,
    pub lifecycle: RequestLifecycle,
    pub usage: TokenUsage,
    pub source: TokenSource,
    pub completeness: UsageCompleteness,
    pub observed_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttemptUsage {
    pub request_id: RequestId,
    pub attempt_id: AttemptId,
    pub model: ModelKey,
    pub lifecycle: RequestLifecycle,
    pub usage: TokenUsage,
    pub source: TokenSource,
    pub completeness: UsageCompleteness,
    pub observed_at_ms: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UsageSummary {
    pub retained_request_count: usize,
    pub retained_attempt_count: usize,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UsageUpdate {
    Inserted,
    Reconciled,
    Duplicate,
    OutOfOrder,
    CapacityExceeded,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UsageError {
    Overflow,
    CapacityExceeded,
}

impl fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => formatter.write_str("usage arithmetic overflow"),
            Self::CapacityExceeded => formatter.write_str("usage retention capacity exceeded"),
        }
    }
}

impl std::error::Error for UsageError {}

#[derive(Clone, Debug)]
pub struct UsageTracker {
    attempt_capacity: usize,
    event_capacity: usize,
    attempts: BTreeMap<AttemptId, AttemptUsage>,
    event_ids: BTreeSet<EventId>,
    event_order: VecDeque<EventId>,
}

impl UsageTracker {
    pub fn new(attempt_capacity: usize, event_capacity: usize) -> Self {
        Self {
            attempt_capacity,
            event_capacity,
            attempts: BTreeMap::new(),
            event_ids: BTreeSet::new(),
            event_order: VecDeque::new(),
        }
    }

    pub fn attempts(&self) -> impl Iterator<Item = &AttemptUsage> {
        self.attempts.values()
    }

    pub fn attempt_count(&self) -> usize {
        self.attempts.len()
    }

    pub fn event_count(&self) -> usize {
        self.event_ids.len()
    }

    pub fn record(&mut self, event: UsageEvent) -> Result<UsageUpdate, UsageError> {
        if self.event_ids.contains(&event.event_id) {
            return Ok(UsageUpdate::Duplicate);
        }
        if let Some(existing) = self.attempts.get(&event.attempt_id) {
            if event.observed_at_ms < existing.observed_at_ms {
                return Ok(UsageUpdate::OutOfOrder);
            }
        } else if self.attempts.len() >= self.attempt_capacity && !self.evict_terminal() {
            return Ok(UsageUpdate::CapacityExceeded);
        }
        if self.event_capacity == 0 {
            return Ok(UsageUpdate::CapacityExceeded);
        }
        if self.event_ids.len() >= self.event_capacity {
            if let Some(oldest) = self.event_order.pop_front() {
                self.event_ids.remove(&oldest);
            }
        }
        self.event_ids.insert(event.event_id);
        self.event_order.push_back(event.event_id);
        match self.attempts.get_mut(&event.attempt_id) {
            Some(existing) => {
                existing.usage.merge(&event.usage)?;
                existing.lifecycle = event.lifecycle;
                existing.source = event.source;
                existing.completeness = event.completeness;
                existing.observed_at_ms = event.observed_at_ms;
                Ok(UsageUpdate::Reconciled)
            }
            None => {
                self.attempts.insert(
                    event.attempt_id,
                    AttemptUsage {
                        request_id: event.request_id,
                        attempt_id: event.attempt_id,
                        model: event.model,
                        lifecycle: event.lifecycle,
                        usage: event.usage,
                        source: event.source,
                        completeness: event.completeness,
                        observed_at_ms: event.observed_at_ms,
                    },
                );
                Ok(UsageUpdate::Inserted)
            }
        }
    }

    pub fn summary(&self) -> Result<UsageSummary, UsageError> {
        let mut summary = UsageSummary {
            retained_attempt_count: self.attempts.len(),
            ..UsageSummary::default()
        };
        let mut requests = BTreeSet::new();
        for attempt in self.attempts.values() {
            requests.insert(attempt.request_id);
            summary.input_tokens =
                checked_add_option(summary.input_tokens, attempt.usage.input_tokens)?;
            summary.output_tokens =
                checked_add_option(summary.output_tokens, attempt.usage.output_tokens)?;
            summary.total_tokens =
                checked_add_option(summary.total_tokens, attempt.usage.effective_total()?)?;
            summary.cached_input_tokens = checked_add_option(
                summary.cached_input_tokens,
                attempt.usage.cached_input_tokens,
            )?;
            summary.reasoning_tokens =
                checked_add_option(summary.reasoning_tokens, attempt.usage.reasoning_tokens)?;
        }
        summary.retained_request_count = requests.len();
        Ok(summary)
    }

    fn evict_terminal(&mut self) -> bool {
        let evict = self
            .attempts
            .iter()
            .find(|(_, attempt)| attempt.lifecycle.is_terminal())
            .map(|(id, _)| *id);
        evict.is_some_and(|id| self.attempts.remove(&id).is_some())
    }
}

fn checked_add_option(left: Option<u64>, right: Option<u64>) -> Result<Option<u64>, UsageError> {
    match (left, right) {
        (Some(left), Some(right)) => left
            .checked_add(right)
            .map(Some)
            .ok_or(UsageError::Overflow),
        (Some(left), None) => Ok(Some(left)),
        (None, Some(right)) => Ok(Some(right)),
        (None, None) => Ok(None),
    }
}
