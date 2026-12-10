use crate::model::{
    AccessState, Availability, CostClassification, EvidenceFreshness, ModelKey, ModelRecord,
    ProviderTerms,
};
use crate::performance::{
    PerformanceSample, PerformanceStore, PerformanceSummary, PerformanceUpdate,
};
use crate::quota::{
    QuotaDecision, QuotaObservation, QuotaStore, QuotaUpdate, RateLimitObservation, RateLimitState,
    RateLimitStore, RateLimitUpdate,
};
use crate::routing::{
    ExclusionReason, ModelExclusion, PreferredModelOutcome, RoutingDecision, RoutingMode,
    RoutingRequest, RoutingState,
};
use crate::usage::{UsageError, UsageEvent, UsageTracker, UsageUpdate};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegistryError {
    DuplicateIdentity(ModelKey),
    UnknownIdentity(ModelKey),
    CapacityExceeded,
    Usage(UsageError),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateIdentity(key) => write!(formatter, "duplicate model identity: {key}"),
            Self::UnknownIdentity(key) => write!(formatter, "unknown model identity: {key}"),
            Self::CapacityExceeded => formatter.write_str("registry capacity exceeded"),
            Self::Usage(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for RegistryError {}

impl From<UsageError> for RegistryError {
    fn from(error: UsageError) -> Self {
        Self::Usage(error)
    }
}

#[derive(Clone, Debug)]
pub struct ModelRegistry {
    capacity: usize,
    models: BTreeMap<ModelKey, ModelRecord>,
    usage: UsageTracker,
    performance: PerformanceStore,
    quotas: QuotaStore,
    rate_limits: RateLimitStore,
}

impl Default for ModelRegistry {
    fn default() -> Self {
        Self::new(256)
    }
}

impl ModelRegistry {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            models: BTreeMap::new(),
            usage: UsageTracker::new(1_024, 4_096),
            performance: PerformanceStore::new(256, 32, 2_048),
            quotas: QuotaStore::new(512),
            rate_limits: RateLimitStore::new(256),
        }
    }

    pub fn with_intelligence_capacities(
        capacity: usize,
        attempts: usize,
        events: usize,
        performance_models: usize,
        performance_samples_per_model: usize,
        performance_samples_total: usize,
        quota_observations: usize,
        rate_limits: usize,
    ) -> Self {
        Self {
            capacity,
            models: BTreeMap::new(),
            usage: UsageTracker::new(attempts, events),
            performance: PerformanceStore::new(
                performance_models,
                performance_samples_per_model,
                performance_samples_total,
            ),
            quotas: QuotaStore::new(quota_observations),
            rate_limits: RateLimitStore::new(rate_limits),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    pub fn register(&mut self, record: ModelRecord) -> Result<(), RegistryError> {
        if self.models.contains_key(&record.key) {
            return Err(RegistryError::DuplicateIdentity(record.key));
        }
        if self.models.len() >= self.capacity {
            return Err(RegistryError::CapacityExceeded);
        }
        self.models.insert(record.key.clone(), record);
        Ok(())
    }

    pub fn update(&mut self, record: ModelRecord) -> Result<(), RegistryError> {
        if !self.models.contains_key(&record.key) {
            return Err(RegistryError::UnknownIdentity(record.key));
        }
        self.models.insert(record.key.clone(), record);
        Ok(())
    }

    pub fn get(&self, key: &ModelKey) -> Option<&ModelRecord> {
        self.models.get(key)
    }

    pub fn list(&self) -> impl Iterator<Item = &ModelRecord> {
        self.models.values()
    }

    pub fn usage(&self) -> &UsageTracker {
        &self.usage
    }

    pub fn performance_summary(&self, key: &ModelKey) -> PerformanceSummary {
        self.performance.summary(key)
    }

    pub fn performance_summaries(&self) -> impl Iterator<Item = (&ModelKey, PerformanceSummary)> {
        self.performance.summaries()
    }

    pub fn record_usage(&mut self, event: UsageEvent) -> Result<UsageUpdate, RegistryError> {
        self.usage.record(event).map_err(RegistryError::from)
    }

    pub fn record_performance(
        &mut self,
        key: ModelKey,
        sample: PerformanceSample,
    ) -> PerformanceUpdate {
        self.performance.record(key, sample)
    }

    pub fn update_quota(&mut self, observation: QuotaObservation) -> QuotaUpdate {
        self.quotas.update(observation)
    }

    pub fn update_rate_limit(&mut self, observation: RateLimitObservation) -> RateLimitUpdate {
        self.rate_limits.update(observation)
    }

    pub fn quotas(&self) -> &QuotaStore {
        &self.quotas
    }

    pub fn rate_limits(&self) -> &RateLimitStore {
        &self.rate_limits
    }

    pub fn route(&self, request: &RoutingRequest) -> RoutingDecision {
        let required_context = match request.input_tokens.checked_add(request.output_tokens) {
            Some(total) => total,
            None => {
                return RoutingDecision {
                    selected: None,
                    state: RoutingState::InvalidRequest,
                    exclusions: Vec::new(),
                    preferred: None,
                };
            }
        };
        let mut eligible = Vec::new();
        let mut exclusions = Vec::new();
        for record in self.models.values() {
            match if request.excluded_models.contains(&record.key) {
                Some(ExclusionReason::ExcludedByRecovery)
            } else {
                self.exclusion_for(record, request, required_context)
            } {
                Some(reason) => exclusions.push(ModelExclusion {
                    model: record.key.clone(),
                    reason,
                }),
                None => eligible.push(Candidate::from_record(
                    record,
                    request.benchmark_identity.as_deref(),
                    self.performance.summary(&record.key),
                )),
            }
        }
        let preferred = if request.mode == RoutingMode::ExplicitPreferred {
            Some(self.preferred_outcome(request, &exclusions, &eligible))
        } else {
            None
        };
        let selected = preferred
            .as_ref()
            .filter(|outcome| outcome.eligible)
            .and_then(|outcome| outcome.model.clone())
            .or_else(|| {
                rank_candidates(
                    &mut eligible,
                    request.mode,
                    request.benchmark_identity.as_deref(),
                );
                eligible.first().map(|candidate| candidate.key.clone())
            });
        match selected {
            Some(model) => RoutingDecision {
                selected: Some(model),
                state: RoutingState::Selected,
                exclusions,
                preferred,
            },
            None => RoutingDecision {
                selected: None,
                state: no_candidate_state(&exclusions),
                exclusions,
                preferred,
            },
        }
    }

    fn preferred_outcome(
        &self,
        request: &RoutingRequest,
        exclusions: &[ModelExclusion],
        eligible: &[Candidate],
    ) -> PreferredModelOutcome {
        let Some(preferred) = request.preferred_model.clone() else {
            return PreferredModelOutcome {
                model: None,
                eligible: false,
                reason: Some(ExclusionReason::PreferredModelMissing),
            };
        };
        if eligible.iter().any(|candidate| candidate.key == preferred) {
            return PreferredModelOutcome {
                model: Some(preferred),
                eligible: true,
                reason: None,
            };
        }
        let reason = exclusions
            .iter()
            .find(|exclusion| exclusion.model == preferred)
            .map(|exclusion| exclusion.reason.clone())
            .or(Some(ExclusionReason::PreferredModelMissing));
        PreferredModelOutcome {
            model: Some(preferred),
            eligible: false,
            reason,
        }
    }

    fn exclusion_for(
        &self,
        record: &ModelRecord,
        request: &RoutingRequest,
        required_context: u64,
    ) -> Option<ExclusionReason> {
        match record.access {
            AccessState::Authorized => {}
            AccessState::Unauthorized => return Some(ExclusionReason::AccessUnauthorized),
            AccessState::Unknown => return Some(ExclusionReason::AccessUnknown),
        }
        match record.provider_terms {
            ProviderTerms::Allowed => {}
            ProviderTerms::Rejected => return Some(ExclusionReason::ProviderTermsRejected),
            ProviderTerms::Unknown => return Some(ExclusionReason::ProviderTermsUnknown),
        }
        match record.availability {
            Availability::Available => {}
            Availability::Unavailable => return Some(ExclusionReason::Unavailable),
            Availability::Unknown => return Some(ExclusionReason::AvailabilityUnknown),
        }
        if request.zero_cost_lock {
            if record.cost_freshness != EvidenceFreshness::Fresh {
                return Some(ExclusionReason::CostEvidenceStale);
            }
            if !record.cost.zero_cost_eligible() {
                return Some(ExclusionReason::CostBlocked(record.cost));
            }
        } else if record.cost == CostClassification::Unknown
            || record.cost_freshness != EvidenceFreshness::Fresh
        {
            return Some(ExclusionReason::CostEvidenceStale);
        }
        if record.metadata_freshness != EvidenceFreshness::Fresh {
            return Some(ExclusionReason::MetadataStale);
        }
        if let Some(capability) = request
            .required_capabilities
            .iter()
            .find(|capability| !record.capabilities.contains(capability))
        {
            return Some(ExclusionReason::MissingCapability(*capability));
        }
        let Some(context_limit) = record.context_limit else {
            return Some(ExclusionReason::ContextLimitUnknown);
        };
        if required_context > context_limit {
            return Some(ExclusionReason::ContextExceeded);
        }
        let Some(output_limit) = record.output_limit else {
            return Some(ExclusionReason::OutputLimitUnknown);
        };
        if request.output_tokens > output_limit {
            return Some(ExclusionReason::OutputExceeded);
        }
        match self.quotas.evaluate(
            &record.key,
            &request.shared_scopes,
            request.now_ms,
            request.unknown_quota_policy,
        ) {
            QuotaDecision::Eligible => {}
            QuotaDecision::Exhausted => return Some(ExclusionReason::QuotaExhausted),
            QuotaDecision::Unknown => return Some(ExclusionReason::QuotaUnknown),
            QuotaDecision::Stale => return Some(ExclusionReason::QuotaStale),
        }
        if let Some(state) =
            self.rate_limits
                .blocking_state(&record.key, &request.shared_scopes, request.now_ms)
        {
            return Some(match state {
                RateLimitState::Active => ExclusionReason::RateLimited,
                RateLimitState::RetryAfterUnknown | RateLimitState::Stale => {
                    ExclusionReason::RateLimitUnknown
                }
                RateLimitState::ExpiredCooldown => ExclusionReason::RateLimitExpired,
                RateLimitState::Clear => ExclusionReason::RateLimited,
            });
        }
        None
    }
}

#[derive(Clone, Debug)]
struct Candidate {
    key: ModelKey,
    suitability: usize,
    benchmark: Option<u64>,
    output_tps_milli: Option<u64>,
    ttft_ms: Option<u64>,
}

impl Candidate {
    fn from_record(
        record: &ModelRecord,
        benchmark_identity: Option<&str>,
        performance: PerformanceSummary,
    ) -> Self {
        Self {
            key: record.key.clone(),
            suitability: record.capabilities.len(),
            benchmark: benchmark_identity
                .and_then(|identity| record.benchmark_for(identity))
                .map(|benchmark| benchmark.score_milli),
            output_tps_milli: performance.average_output_tps_milli,
            ttft_ms: performance.average_ttft_ms,
        }
    }
}

fn rank_candidates(
    candidates: &mut [Candidate],
    mode: RoutingMode,
    _benchmark_identity: Option<&str>,
) {
    candidates.sort_by(|left, right| {
        let ordering = match mode {
            RoutingMode::Balanced | RoutingMode::ExplicitPreferred => left
                .suitability
                .cmp(&right.suitability)
                .reverse()
                .then_with(|| right.benchmark.cmp(&left.benchmark))
                .then_with(|| right.output_tps_milli.cmp(&left.output_tps_milli))
                .then_with(|| left.ttft_ms.cmp(&right.ttft_ms)),
            RoutingMode::QualityFirst => right
                .benchmark
                .cmp(&left.benchmark)
                .then_with(|| left.suitability.cmp(&right.suitability).reverse())
                .then_with(|| right.output_tps_milli.cmp(&left.output_tps_milli))
                .then_with(|| left.ttft_ms.cmp(&right.ttft_ms)),
            RoutingMode::SpeedFirst => right
                .output_tps_milli
                .cmp(&left.output_tps_milli)
                .then_with(|| left.ttft_ms.cmp(&right.ttft_ms))
                .then_with(|| left.suitability.cmp(&right.suitability).reverse())
                .then_with(|| right.benchmark.cmp(&left.benchmark)),
        };
        if ordering == Ordering::Equal {
            left.key.cmp(&right.key)
        } else {
            ordering
        }
    });
}

fn no_candidate_state(exclusions: &[ModelExclusion]) -> RoutingState {
    if exclusions.iter().any(|exclusion| {
        matches!(
            exclusion.reason,
            ExclusionReason::QuotaExhausted
                | ExclusionReason::QuotaUnknown
                | ExclusionReason::QuotaStale
        )
    }) {
        return RoutingState::WaitingForQuota;
    }
    if exclusions.iter().any(|exclusion| {
        matches!(
            exclusion.reason,
            ExclusionReason::AccessUnknown
                | ExclusionReason::ProviderTermsUnknown
                | ExclusionReason::AvailabilityUnknown
                | ExclusionReason::RateLimited
                | ExclusionReason::RateLimitUnknown
                | ExclusionReason::RateLimitExpired
        )
    }) {
        return RoutingState::WaitingForProvider;
    }
    if exclusions.iter().any(|exclusion| {
        matches!(
            exclusion.reason,
            ExclusionReason::AccessUnauthorized
                | ExclusionReason::ProviderTermsRejected
                | ExclusionReason::CostBlocked(_)
                | ExclusionReason::CostEvidenceStale
        )
    }) {
        return RoutingState::WaitingForUser;
    }
    RoutingState::NoCompatibleModel
}
