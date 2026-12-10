mod model;
mod performance;
mod quota;
mod registry;
mod routing;
mod usage;

pub use model::{
    AccessState, Availability, BenchmarkComparability, BenchmarkEvidence, BenchmarkVerification,
    Capability, CostClassification, EvidenceFreshness, ModelId, ModelIdentityError, ModelKey,
    ModelRecord, ProviderId, ProviderTerms,
};
pub use performance::{
    MetricSource, PerformanceError, PerformanceSample, PerformanceStore, PerformanceSummary,
    PerformanceUpdate, RequestTiming,
};
pub use quota::{
    QuotaDecision, QuotaObservation, QuotaScope, QuotaState, QuotaStore, QuotaUpdate,
    QuotaWindowKind, RateLimitDecision, RateLimitObservation, RateLimitScope, RateLimitState,
    RateLimitStore, RateLimitUpdate, UnknownQuotaPolicy,
};
pub use registry::{ModelRegistry, RegistryError};
pub use routing::{
    ExclusionReason, ModelExclusion, PreferredModelOutcome, RoutingDecision, RoutingMode,
    RoutingRequest, RoutingState,
};
pub use usage::{
    AttemptId, AttemptUsage, EventId, RequestId, RequestLifecycle, TokenSource, TokenUsage,
    UsageCompleteness, UsageError, UsageEvent, UsageSummary, UsageTracker, UsageUpdate,
};

use std::collections::BTreeMap;

pub fn approved_provider_targets() -> &'static [ProviderId; 6] {
    &ProviderId::ALL
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObservatorySnapshot {
    pub usage: UsageSummary,
    pub performance: BTreeMap<ModelKey, PerformanceSummary>,
    pub quota_observations: Vec<QuotaObservation>,
    pub rate_limit_observations: Vec<RateLimitObservation>,
}

pub struct ObservatoryModel;

impl ObservatoryModel {
    pub fn snapshot(registry: &ModelRegistry) -> Result<ObservatorySnapshot, UsageError> {
        let performance = registry
            .performance_summaries()
            .map(|(key, summary)| (key.clone(), summary))
            .collect();
        Ok(ObservatorySnapshot {
            usage: registry.usage().summary()?,
            performance,
            quota_observations: registry.quotas().observations().cloned().collect(),
            rate_limit_observations: registry.rate_limits().observations().cloned().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_targets_are_exact_and_separate() {
        let names: Vec<&str> = approved_provider_targets()
            .iter()
            .map(|provider| provider.as_str())
            .collect();
        assert_eq!(
            names,
            vec![
                "agnes-ai",
                "clinepass",
                "groq",
                "opencode-go",
                "opencode-zen",
                "openrouter"
            ]
        );
        assert_ne!(ProviderId::OpenCodeGo, ProviderId::OpenCodeZen);
    }

    #[test]
    fn composite_identity_prevents_cross_provider_collision() {
        let go = ModelKey::new(ProviderId::OpenCodeGo, "same-model").unwrap();
        let zen = ModelKey::new(ProviderId::OpenCodeZen, "same-model").unwrap();
        assert_ne!(go, zen);
        let mut registry = ModelRegistry::default();
        assert!(registry.register(ModelRecord::unverified(go)).is_ok());
        assert!(registry.register(ModelRecord::unverified(zen)).is_ok());
    }
}
