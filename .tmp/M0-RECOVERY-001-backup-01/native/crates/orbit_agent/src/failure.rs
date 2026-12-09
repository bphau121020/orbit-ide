use std::time::Duration;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FailureCategory {
    RateLimited,
    QuotaExhausted,
    AuthenticationFailure,
    AuthorizationFailure,
    ProviderUnavailable,
    ModelUnavailable,
    Timeout,
    NetworkFailure,
    ContextLimitExceeded,
    InvalidRequest,
    UserCancellation,
    ToolExecutionFailure,
    UnknownExecutionOutcome,
    UnknownProviderError,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Retryability {
    Retryable,
    NotRetryable,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FailoverEligibility {
    Eligible,
    Ineligible,
    RequiresRevalidation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecoverySafety {
    Safe,
    RequiresReconciliation,
    Blocked,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FailureClassification {
    pub category: FailureCategory,
    pub retryability: Retryability,
    pub failover: FailoverEligibility,
    pub recovery_safety: RecoverySafety,
    pub retry_after: Option<Duration>,
    pub detail: Option<String>,
}

impl FailureClassification {
    pub fn from_category(category: FailureCategory) -> Self {
        let (retryability, failover, recovery_safety) = match category {
            FailureCategory::RateLimited | FailureCategory::QuotaExhausted => (
                Retryability::Retryable,
                FailoverEligibility::Eligible,
                RecoverySafety::Safe,
            ),
            FailureCategory::ProviderUnavailable | FailureCategory::ModelUnavailable => (
                Retryability::Retryable,
                FailoverEligibility::Eligible,
                RecoverySafety::Safe,
            ),
            FailureCategory::Timeout | FailureCategory::NetworkFailure => (
                Retryability::Unknown,
                FailoverEligibility::RequiresRevalidation,
                RecoverySafety::RequiresReconciliation,
            ),
            FailureCategory::UnknownProviderError => (
                Retryability::Unknown,
                FailoverEligibility::RequiresRevalidation,
                RecoverySafety::RequiresReconciliation,
            ),
            FailureCategory::ToolExecutionFailure => (
                Retryability::NotRetryable,
                FailoverEligibility::Ineligible,
                RecoverySafety::RequiresReconciliation,
            ),
            FailureCategory::UnknownExecutionOutcome => (
                Retryability::NotRetryable,
                FailoverEligibility::Ineligible,
                RecoverySafety::RequiresReconciliation,
            ),
            FailureCategory::AuthenticationFailure | FailureCategory::AuthorizationFailure => (
                Retryability::NotRetryable,
                FailoverEligibility::Ineligible,
                RecoverySafety::Blocked,
            ),
            FailureCategory::ContextLimitExceeded | FailureCategory::InvalidRequest => (
                Retryability::NotRetryable,
                FailoverEligibility::Ineligible,
                RecoverySafety::Safe,
            ),
            FailureCategory::UserCancellation => (
                Retryability::NotRetryable,
                FailoverEligibility::Ineligible,
                RecoverySafety::Blocked,
            ),
        };
        Self {
            category,
            retryability,
            failover,
            recovery_safety,
            retry_after: None,
            detail: None,
        }
    }

    pub fn with_retry_after(mut self, retry_after: Duration) -> Self {
        self.retry_after = Some(retry_after);
        self
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}
