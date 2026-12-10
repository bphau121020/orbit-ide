use crate::model::{Capability, CostClassification, ModelKey};
use crate::quota::UnknownQuotaPolicy;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoutingMode {
    Balanced,
    QualityFirst,
    SpeedFirst,
    ExplicitPreferred,
}

#[derive(Clone, Debug)]
pub struct RoutingRequest {
    pub required_capabilities: BTreeSet<Capability>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub benchmark_identity: Option<String>,
    pub mode: RoutingMode,
    pub preferred_model: Option<ModelKey>,
    pub now_ms: u64,
    pub unknown_quota_policy: UnknownQuotaPolicy,
    pub zero_cost_lock: bool,
    pub shared_scopes: BTreeSet<String>,
    pub excluded_models: BTreeSet<ModelKey>,
}

impl Default for RoutingRequest {
    fn default() -> Self {
        Self {
            required_capabilities: BTreeSet::new(),
            input_tokens: 0,
            output_tokens: 0,
            benchmark_identity: None,
            mode: RoutingMode::Balanced,
            preferred_model: None,
            now_ms: 0,
            unknown_quota_policy: UnknownQuotaPolicy::Block,
            zero_cost_lock: orbit_core::LocalFirstPolicy::zero_cost_lock_enabled(),
            shared_scopes: BTreeSet::new(),
            excluded_models: BTreeSet::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExclusionReason {
    AccessUnauthorized,
    AccessUnknown,
    ProviderTermsRejected,
    ProviderTermsUnknown,
    Unavailable,
    AvailabilityUnknown,
    CostBlocked(CostClassification),
    CostEvidenceStale,
    MissingCapability(Capability),
    ContextLimitUnknown,
    ContextOverflow,
    ContextExceeded,
    OutputLimitUnknown,
    OutputOverflow,
    OutputExceeded,
    MetadataStale,
    QuotaExhausted,
    QuotaUnknown,
    QuotaStale,
    RateLimited,
    RateLimitUnknown,
    RateLimitExpired,
    PreferredModelIneligible,
    PreferredModelMissing,
    ExcludedByRecovery,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelExclusion {
    pub model: ModelKey,
    pub reason: ExclusionReason,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoutingState {
    Selected,
    WaitingForQuota,
    WaitingForProvider,
    WaitingForUser,
    NoCompatibleModel,
    InvalidRequest,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreferredModelOutcome {
    pub model: Option<ModelKey>,
    pub eligible: bool,
    pub reason: Option<ExclusionReason>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutingDecision {
    pub selected: Option<ModelKey>,
    pub state: RoutingState,
    pub exclusions: Vec<ModelExclusion>,
    pub preferred: Option<PreferredModelOutcome>,
}

impl RoutingDecision {
    pub fn selected(model: ModelKey) -> Self {
        Self {
            selected: Some(model),
            state: RoutingState::Selected,
            exclusions: Vec::new(),
            preferred: None,
        }
    }
}
