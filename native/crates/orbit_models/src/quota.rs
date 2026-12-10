use crate::model::{ModelKey, ProviderId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum QuotaScope {
    Account(String),
    Provider(ProviderId),
    Model(ModelKey),
    Shared(String),
}

impl QuotaScope {
    fn applies_to(&self, key: &ModelKey, shared_scopes: &BTreeSet<String>) -> bool {
        match self {
            Self::Account(_) => true,
            Self::Provider(provider) => provider == &key.provider,
            Self::Model(model) => model == key,
            Self::Shared(scope) => shared_scopes.contains(scope),
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum QuotaWindowKind {
    PerMinute,
    Rolling,
    Daily,
    Weekly,
    Monthly,
    ProviderDefined(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuotaState {
    Available,
    Exhausted,
    Unknown,
    Stale,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnknownQuotaPolicy {
    Block,
    UserApproved,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaObservation {
    pub scope: QuotaScope,
    pub window: QuotaWindowKind,
    pub request_limit: Option<u64>,
    pub token_limit: Option<u64>,
    pub remaining_requests: Option<u64>,
    pub remaining_tokens: Option<u64>,
    pub reset_at_ms: Option<u64>,
    pub observed_at_ms: u64,
    pub freshness: crate::model::EvidenceFreshness,
    pub state: QuotaState,
    pub provenance: String,
}

impl QuotaObservation {
    pub fn key(&self) -> (QuotaScope, QuotaWindowKind) {
        (self.scope.clone(), self.window.clone())
    }

    pub fn effective_state(&self, now_ms: u64) -> QuotaState {
        if self.reset_at_ms.is_some_and(|reset| reset <= now_ms) {
            return QuotaState::Stale;
        }
        if self.freshness != crate::model::EvidenceFreshness::Fresh {
            return QuotaState::Stale;
        }
        if self.state == QuotaState::Exhausted
            || self.remaining_requests == Some(0)
            || self.remaining_tokens == Some(0)
        {
            return QuotaState::Exhausted;
        }
        self.state
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuotaUpdate {
    Inserted,
    Replaced,
    Duplicate,
    OlderIgnored,
    PreservedExhaustion,
    CapacityExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QuotaDecision {
    Eligible,
    Exhausted,
    Unknown,
    Stale,
}

#[derive(Clone, Debug)]
pub struct QuotaStore {
    capacity: usize,
    observations: BTreeMap<(QuotaScope, QuotaWindowKind), QuotaObservation>,
}

impl QuotaStore {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            observations: BTreeMap::new(),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.observations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.observations.is_empty()
    }

    pub fn update(&mut self, observation: QuotaObservation) -> QuotaUpdate {
        let key = observation.key();
        if let Some(existing) = self.observations.get(&key) {
            if observation.observed_at_ms < existing.observed_at_ms {
                return QuotaUpdate::OlderIgnored;
            }
            if observation == *existing {
                return QuotaUpdate::Duplicate;
            }
            if observation.state == QuotaState::Unknown
                && existing.effective_state(observation.observed_at_ms) == QuotaState::Exhausted
            {
                return QuotaUpdate::PreservedExhaustion;
            }
            self.observations.insert(key, observation);
            return QuotaUpdate::Replaced;
        }
        if self.observations.len() >= self.capacity {
            return QuotaUpdate::CapacityExceeded;
        }
        self.observations.insert(key, observation);
        QuotaUpdate::Inserted
    }

    pub fn evaluate(
        &self,
        key: &ModelKey,
        shared_scopes: &BTreeSet<String>,
        now_ms: u64,
        policy: UnknownQuotaPolicy,
    ) -> QuotaDecision {
        let mut saw_unknown = false;
        let mut saw_stale = false;
        for observation in self.observations.values() {
            if !observation.scope.applies_to(key, shared_scopes) {
                continue;
            }
            match observation.effective_state(now_ms) {
                QuotaState::Exhausted => return QuotaDecision::Exhausted,
                QuotaState::Unknown => saw_unknown = true,
                QuotaState::Stale => saw_stale = true,
                QuotaState::Available => {}
            }
        }
        if saw_stale {
            return QuotaDecision::Stale;
        }
        if saw_unknown && policy == UnknownQuotaPolicy::Block {
            return QuotaDecision::Unknown;
        }
        QuotaDecision::Eligible
    }

    pub fn observations(&self) -> impl Iterator<Item = &QuotaObservation> {
        self.observations.values()
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RateLimitScope {
    Account(String),
    Provider(ProviderId),
    Model(ModelKey),
    Shared(String),
}

impl RateLimitScope {
    fn applies_to(&self, key: &ModelKey, shared_scopes: &BTreeSet<String>) -> bool {
        match self {
            Self::Account(_) => true,
            Self::Provider(provider) => provider == &key.provider,
            Self::Model(model) => model == key,
            Self::Shared(scope) => shared_scopes.contains(scope),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateLimitState {
    Clear,
    Active,
    RetryAfterUnknown,
    ExpiredCooldown,
    Stale,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RateLimitObservation {
    pub scope: RateLimitScope,
    pub retry_at_ms: Option<u64>,
    pub observed_at_ms: u64,
    pub freshness: crate::model::EvidenceFreshness,
    pub state: RateLimitState,
    pub provenance: String,
}

impl RateLimitObservation {
    pub fn effective_state(&self, now_ms: u64) -> RateLimitState {
        if self.freshness != crate::model::EvidenceFreshness::Fresh {
            return RateLimitState::Stale;
        }
        if self.state == RateLimitState::Active {
            return match self.retry_at_ms {
                Some(retry_at) if retry_at > now_ms => RateLimitState::Active,
                Some(_) => RateLimitState::ExpiredCooldown,
                None => RateLimitState::RetryAfterUnknown,
            };
        }
        self.state
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateLimitUpdate {
    Inserted,
    Replaced,
    Duplicate,
    OlderIgnored,
    CapacityExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RateLimitDecision {
    Eligible,
    Blocked,
}

#[derive(Clone, Debug)]
pub struct RateLimitStore {
    capacity: usize,
    observations: BTreeMap<RateLimitScope, RateLimitObservation>,
}

impl RateLimitStore {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            observations: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.observations.len()
    }

    pub fn update(&mut self, observation: RateLimitObservation) -> RateLimitUpdate {
        let key = observation.scope.clone();
        if let Some(existing) = self.observations.get(&key) {
            if observation.observed_at_ms < existing.observed_at_ms {
                return RateLimitUpdate::OlderIgnored;
            }
            if observation == *existing {
                return RateLimitUpdate::Duplicate;
            }
            self.observations.insert(key, observation);
            return RateLimitUpdate::Replaced;
        }
        if self.observations.len() >= self.capacity {
            return RateLimitUpdate::CapacityExceeded;
        }
        self.observations.insert(key, observation);
        RateLimitUpdate::Inserted
    }

    pub fn evaluate(
        &self,
        key: &ModelKey,
        shared_scopes: &BTreeSet<String>,
        now_ms: u64,
    ) -> RateLimitDecision {
        if self.blocking_state(key, shared_scopes, now_ms).is_some() {
            RateLimitDecision::Blocked
        } else {
            RateLimitDecision::Eligible
        }
    }

    pub fn blocking_state(
        &self,
        key: &ModelKey,
        shared_scopes: &BTreeSet<String>,
        now_ms: u64,
    ) -> Option<RateLimitState> {
        self.observations.values().find_map(|observation| {
            if !observation.scope.applies_to(key, shared_scopes) {
                return None;
            }
            let state = observation.effective_state(now_ms);
            (!matches!(state, RateLimitState::Clear)).then_some(state)
        })
    }

    pub fn observations(&self) -> impl Iterator<Item = &RateLimitObservation> {
        self.observations.values()
    }
}
