use std::collections::BTreeSet;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ProviderId {
    AgnesAi,
    ClinePass,
    Groq,
    OpenCodeGo,
    OpenCodeZen,
    OpenRouter,
}

impl ProviderId {
    pub const ALL: [Self; 6] = [
        Self::AgnesAi,
        Self::ClinePass,
        Self::Groq,
        Self::OpenCodeGo,
        Self::OpenCodeZen,
        Self::OpenRouter,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AgnesAi => "agnes-ai",
            Self::ClinePass => "clinepass",
            Self::Groq => "groq",
            Self::OpenCodeGo => "opencode-go",
            Self::OpenCodeZen => "opencode-zen",
            Self::OpenRouter => "openrouter",
        }
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ModelId(String);

impl ModelId {
    pub fn new(value: impl Into<String>) -> Result<Self, ModelIdentityError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ModelIdentityError::EmptyModelId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ModelKey {
    pub provider: ProviderId,
    pub model: ModelId,
}

impl ModelKey {
    pub fn new(provider: ProviderId, model: impl Into<String>) -> Result<Self, ModelIdentityError> {
        Ok(Self {
            provider,
            model: ModelId::new(model)?,
        })
    }
}

impl fmt::Display for ModelKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.provider, self.model)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Capability {
    Chat,
    Coding,
    Streaming,
    ToolCalling,
    Vision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessState {
    Authorized,
    Unauthorized,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProviderTerms {
    Allowed,
    Rejected,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Availability {
    Available,
    Unavailable,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CostClassification {
    VerifiedFree,
    VerifiedCoveredEntitlement,
    Paid,
    PotentialOverage,
    Unknown,
}

impl CostClassification {
    pub const fn zero_cost_eligible(self) -> bool {
        matches!(self, Self::VerifiedFree | Self::VerifiedCoveredEntitlement)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EvidenceFreshness {
    Fresh,
    Stale,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchmarkVerification {
    Verified,
    Estimated,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchmarkComparability {
    Comparable,
    Incomparable,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenchmarkEvidence {
    pub identity: String,
    pub methodology: String,
    pub provenance: String,
    pub score_milli: u64,
    pub measured_at_ms: u64,
    pub verification: BenchmarkVerification,
    pub comparability: BenchmarkComparability,
    pub freshness: EvidenceFreshness,
}

impl BenchmarkEvidence {
    pub fn comparable_for(&self, identity: &str) -> bool {
        self.identity == identity
            && self.verification == BenchmarkVerification::Verified
            && self.comparability == BenchmarkComparability::Comparable
            && self.freshness == EvidenceFreshness::Fresh
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelRecord {
    pub key: ModelKey,
    pub display_name: String,
    pub capabilities: BTreeSet<Capability>,
    pub context_limit: Option<u64>,
    pub output_limit: Option<u64>,
    pub access: AccessState,
    pub provider_terms: ProviderTerms,
    pub availability: Availability,
    pub cost: CostClassification,
    pub cost_freshness: EvidenceFreshness,
    pub benchmark: Option<BenchmarkEvidence>,
    pub metadata_freshness: EvidenceFreshness,
    pub metadata_provenance: String,
}

impl ModelRecord {
    pub fn unverified(key: ModelKey) -> Self {
        Self {
            display_name: key.model.to_string(),
            key,
            capabilities: BTreeSet::new(),
            context_limit: None,
            output_limit: None,
            access: AccessState::Unknown,
            provider_terms: ProviderTerms::Unknown,
            availability: Availability::Unknown,
            cost: CostClassification::Unknown,
            cost_freshness: EvidenceFreshness::Unknown,
            benchmark: None,
            metadata_freshness: EvidenceFreshness::Unknown,
            metadata_provenance: String::new(),
        }
    }

    pub fn has_capabilities(&self, required: &BTreeSet<Capability>) -> bool {
        required.is_subset(&self.capabilities)
    }

    pub fn benchmark_for(&self, identity: &str) -> Option<&BenchmarkEvidence> {
        self.benchmark
            .as_ref()
            .filter(|benchmark| benchmark.comparable_for(identity))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelIdentityError {
    EmptyModelId,
}

impl fmt::Display for ModelIdentityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyModelId => formatter.write_str("model identity must not be empty"),
        }
    }
}

impl std::error::Error for ModelIdentityError {}
