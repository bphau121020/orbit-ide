use orbit_models::*;
use std::collections::BTreeSet;
use std::time::Duration;

fn key() -> ModelKey {
    ModelKey::new(ProviderId::Groq, "fixture").unwrap()
}

fn eligible_record() -> ModelRecord {
    ModelRecord {
        key: key(),
        display_name: "fixture".to_owned(),
        capabilities: BTreeSet::from([Capability::Coding]),
        context_limit: Some(1_000),
        output_limit: Some(500),
        access: AccessState::Authorized,
        provider_terms: ProviderTerms::Allowed,
        availability: Availability::Available,
        cost: CostClassification::VerifiedFree,
        cost_freshness: EvidenceFreshness::Fresh,
        benchmark: None,
        metadata_freshness: EvidenceFreshness::Fresh,
        metadata_provenance: "synthetic".to_owned(),
    }
}

fn usage_event(event_id: u64, completeness: UsageCompleteness, at: u64) -> UsageEvent {
    UsageEvent {
        event_id: EventId(event_id),
        request_id: RequestId(1),
        attempt_id: AttemptId(1),
        model: key(),
        lifecycle: if completeness == UsageCompleteness::Final {
            RequestLifecycle::Completed
        } else {
            RequestLifecycle::Streaming
        },
        usage: TokenUsage::default(),
        source: TokenSource::Reported,
        completeness,
        observed_at_ms: at,
    }
}

#[test]
fn partial_final_reconciliation_preserves_sparse_fields_and_deduplicates() {
    let mut tracker = UsageTracker::new(8, 8);
    let mut partial = usage_event(1, UsageCompleteness::Partial, 1);
    partial.usage.input_tokens = Some(10);
    partial.usage.cached_input_tokens = Some(4);
    assert_eq!(tracker.record(partial).unwrap(), UsageUpdate::Inserted);
    let mut final_event = usage_event(2, UsageCompleteness::Final, 2);
    final_event.usage.output_tokens = Some(5);
    assert_eq!(
        tracker.record(final_event).unwrap(),
        UsageUpdate::Reconciled
    );
    let duplicate = usage_event(2, UsageCompleteness::Final, 3);
    assert_eq!(tracker.record(duplicate).unwrap(), UsageUpdate::Duplicate);
    let summary = tracker.summary().unwrap();
    assert_eq!(summary.input_tokens, Some(10));
    assert_eq!(summary.output_tokens, Some(5));
    assert_eq!(summary.total_tokens, Some(15));
    assert_eq!(summary.cached_input_tokens, Some(4));
}

#[test]
fn failed_and_cancelled_attempt_usage_remains_visible() {
    let mut tracker = UsageTracker::new(8, 8);
    let mut failed = usage_event(1, UsageCompleteness::Final, 1);
    failed.attempt_id = AttemptId(1);
    failed.lifecycle = RequestLifecycle::Failed;
    failed.usage.output_tokens = Some(7);
    tracker.record(failed).unwrap();
    let mut cancelled = usage_event(2, UsageCompleteness::Final, 2);
    cancelled.attempt_id = AttemptId(2);
    cancelled.lifecycle = RequestLifecycle::Cancelled;
    cancelled.usage.output_tokens = Some(3);
    tracker.record(cancelled).unwrap();
    assert_eq!(tracker.summary().unwrap().output_tokens, Some(10));
}

#[test]
fn out_of_order_usage_does_not_replace_newer_observation() {
    let mut tracker = UsageTracker::new(8, 8);
    tracker
        .record(usage_event(1, UsageCompleteness::Partial, 20))
        .unwrap();
    assert_eq!(
        tracker
            .record(usage_event(2, UsageCompleteness::Final, 10))
            .unwrap(),
        UsageUpdate::OutOfOrder
    );
}

#[test]
fn timing_uses_meaningful_output_and_never_fabricates_single_token_tps() {
    let timing = RequestTiming {
        request_start: Duration::from_millis(10),
        first_meaningful_output: Some(Duration::from_millis(30)),
        last_meaningful_output: Some(Duration::from_millis(130)),
        stream_completion: Some(Duration::from_millis(150)),
    };
    assert_eq!(timing.ttft().unwrap(), Some(Duration::from_millis(20)));
    assert_eq!(timing.output_tps_milli(20).unwrap(), Some(200));
    let single = RequestTiming {
        last_meaningful_output: Some(Duration::from_millis(130)),
        ..timing
    };
    assert_eq!(single.output_tps_milli(1).unwrap(), Some(10));
    let no_interval = RequestTiming {
        last_meaningful_output: timing.first_meaningful_output,
        ..timing
    };
    assert_eq!(no_interval.output_tps_milli(1).unwrap(), None);
}

#[test]
fn performance_aggregation_is_observed_only_bounded_and_isolated() {
    let first = key();
    let second = ModelKey::new(ProviderId::OpenRouter, "fixture").unwrap();
    let mut store = PerformanceStore::new(2, 2, 2);
    let estimated = PerformanceSample {
        ttft_ms: Some(1),
        output_tps_milli: Some(10_000),
        source: MetricSource::Estimated,
        observed_at_ms: 1,
        freshness: EvidenceFreshness::Fresh,
    };
    assert_eq!(
        store.record(first.clone(), estimated),
        PerformanceUpdate::EstimatedIgnored
    );
    for at in 1..=3 {
        assert_eq!(
            store.record(
                first.clone(),
                PerformanceSample {
                    ttft_ms: Some(at),
                    output_tps_milli: Some(100),
                    source: MetricSource::Observed,
                    observed_at_ms: at,
                    freshness: EvidenceFreshness::Fresh,
                }
            ),
            PerformanceUpdate::Inserted
        );
    }
    assert_eq!(store.sample_count(), 2);
    assert_eq!(store.summary(&second).sample_count, 0);
}

#[test]
fn quota_is_conservative_across_scopes_windows_and_unknown_policy() {
    let mut store = QuotaStore::new(8);
    let observation = QuotaObservation {
        scope: QuotaScope::Provider(ProviderId::Groq),
        window: QuotaWindowKind::Daily,
        request_limit: Some(10),
        token_limit: None,
        remaining_requests: Some(0),
        remaining_tokens: None,
        reset_at_ms: Some(1_000),
        observed_at_ms: 10,
        freshness: EvidenceFreshness::Fresh,
        state: QuotaState::Exhausted,
        provenance: "synthetic".to_owned(),
    };
    assert_eq!(store.update(observation.clone()), QuotaUpdate::Inserted);
    assert_eq!(
        store.evaluate(&key(), &BTreeSet::new(), 100, UnknownQuotaPolicy::Block),
        QuotaDecision::Exhausted
    );
    let unknown = QuotaObservation {
        state: QuotaState::Unknown,
        observed_at_ms: 20,
        ..observation
    };
    assert_eq!(store.update(unknown), QuotaUpdate::PreservedExhaustion);
    assert_eq!(
        store.evaluate(
            &key(),
            &BTreeSet::new(),
            100,
            UnknownQuotaPolicy::UserApproved
        ),
        QuotaDecision::Exhausted
    );
}

#[test]
fn unknown_quota_requires_explicit_approval_but_never_bypasses_cost_filters() {
    let mut quota = QuotaStore::new(2);
    quota.update(QuotaObservation {
        scope: QuotaScope::Account("fixture".to_owned()),
        window: QuotaWindowKind::ProviderDefined("unknown-window".to_owned()),
        request_limit: None,
        token_limit: None,
        remaining_requests: None,
        remaining_tokens: None,
        reset_at_ms: None,
        observed_at_ms: 1,
        freshness: EvidenceFreshness::Fresh,
        state: QuotaState::Unknown,
        provenance: "synthetic".to_owned(),
    });
    assert_eq!(
        quota.evaluate(&key(), &BTreeSet::new(), 2, UnknownQuotaPolicy::Block),
        QuotaDecision::Unknown
    );
    assert_eq!(
        quota.evaluate(
            &key(),
            &BTreeSet::new(),
            2,
            UnknownQuotaPolicy::UserApproved
        ),
        QuotaDecision::Eligible
    );
}

#[test]
fn stale_reset_and_rate_limit_do_not_self_clear() {
    let mut quota = QuotaStore::new(2);
    quota.update(QuotaObservation {
        scope: QuotaScope::Model(key()),
        window: QuotaWindowKind::Rolling,
        request_limit: None,
        token_limit: None,
        remaining_requests: Some(1),
        remaining_tokens: None,
        reset_at_ms: Some(10),
        observed_at_ms: 1,
        freshness: EvidenceFreshness::Fresh,
        state: QuotaState::Available,
        provenance: "synthetic".to_owned(),
    });
    assert_eq!(
        quota.evaluate(&key(), &BTreeSet::new(), 10, UnknownQuotaPolicy::Block),
        QuotaDecision::Stale
    );
    let mut rate = RateLimitStore::new(2);
    rate.update(RateLimitObservation {
        scope: RateLimitScope::Model(key()),
        retry_at_ms: Some(10),
        observed_at_ms: 1,
        freshness: EvidenceFreshness::Fresh,
        state: RateLimitState::Active,
        provenance: "synthetic".to_owned(),
    });
    assert_eq!(
        rate.evaluate(&key(), &BTreeSet::new(), 10),
        RateLimitDecision::Blocked
    );
}

#[test]
fn registry_projection_and_observatory_are_local_read_models() {
    let mut registry = ModelRegistry::default();
    registry.register(eligible_record()).unwrap();
    let mut event = usage_event(1, UsageCompleteness::Final, 1);
    event.usage.output_tokens = Some(2);
    registry.record_usage(event).unwrap();
    registry.record_performance(
        key(),
        PerformanceSample {
            ttft_ms: Some(10),
            output_tps_milli: Some(200),
            source: MetricSource::Observed,
            observed_at_ms: 1,
            freshness: EvidenceFreshness::Fresh,
        },
    );
    let snapshot = ObservatoryModel::snapshot(&registry).unwrap();
    assert_eq!(snapshot.usage.retained_attempt_count, 1);
    assert_eq!(snapshot.performance.get(&key()).unwrap().sample_count, 1);
    assert!(snapshot.quota_observations.is_empty());
    assert!(snapshot.rate_limit_observations.is_empty());
}
