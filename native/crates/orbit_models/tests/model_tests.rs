use orbit_models::*;
use std::collections::BTreeSet;

fn record(provider: ProviderId, model: &str, cost: CostClassification) -> ModelRecord {
    ModelRecord {
        key: ModelKey::new(provider, model).expect("fixture identity"),
        display_name: model.to_owned(),
        capabilities: BTreeSet::from([Capability::Chat, Capability::Coding, Capability::Streaming]),
        context_limit: Some(8_192),
        output_limit: Some(1_024),
        access: AccessState::Authorized,
        provider_terms: ProviderTerms::Allowed,
        availability: Availability::Available,
        cost,
        cost_freshness: EvidenceFreshness::Fresh,
        benchmark: None,
        metadata_freshness: EvidenceFreshness::Fresh,
        metadata_provenance: "synthetic-fixture".to_owned(),
    }
}

fn request(mode: RoutingMode) -> RoutingRequest {
    RoutingRequest {
        required_capabilities: BTreeSet::from([Capability::Coding]),
        input_tokens: 100,
        output_tokens: 200,
        mode,
        now_ms: 100,
        ..RoutingRequest::default()
    }
}

#[test]
fn registry_rejects_duplicate_identity_without_overwrite() {
    let key = ModelKey::new(ProviderId::Groq, "fixture").unwrap();
    let mut registry = ModelRegistry::new(4);
    assert!(
        registry
            .register(record(
                ProviderId::Groq,
                "fixture",
                CostClassification::VerifiedFree
            ))
            .is_ok()
    );
    assert_eq!(
        registry.register(ModelRecord::unverified(key.clone())),
        Err(RegistryError::DuplicateIdentity(key.clone()))
    );
    assert_eq!(
        registry.get(&key).unwrap().cost,
        CostClassification::VerifiedFree
    );
}

#[test]
fn zero_cost_lock_blocks_paid_unknown_and_potential_overage() {
    let mut registry = ModelRegistry::new(8);
    for (provider, model, cost) in [
        (ProviderId::Groq, "paid", CostClassification::Paid),
        (
            ProviderId::OpenRouter,
            "unknown",
            CostClassification::Unknown,
        ),
        (
            ProviderId::OpenCodeZen,
            "overage",
            CostClassification::PotentialOverage,
        ),
    ] {
        registry.register(record(provider, model, cost)).unwrap();
    }
    let decision = registry.route(&request(RoutingMode::Balanced));
    assert_eq!(decision.selected, None);
    assert_eq!(decision.state, RoutingState::WaitingForUser);
    assert_eq!(decision.exclusions.len(), 3);
}

#[test]
fn covered_entitlement_is_eligible_only_with_fresh_evidence() {
    let mut registry = ModelRegistry::new(4);
    registry
        .register(record(
            ProviderId::OpenCodeGo,
            "covered",
            CostClassification::VerifiedCoveredEntitlement,
        ))
        .unwrap();
    assert_eq!(
        registry.route(&request(RoutingMode::Balanced)).state,
        RoutingState::Selected
    );
}

#[test]
fn routing_modes_are_deterministic_and_explicit_preference_is_safe() {
    let mut fast = record(ProviderId::Groq, "fast", CostClassification::VerifiedFree);
    fast.benchmark = Some(BenchmarkEvidence {
        identity: "coding-v1".to_owned(),
        methodology: "synthetic".to_owned(),
        provenance: "fixture".to_owned(),
        score_milli: 700,
        measured_at_ms: 1,
        verification: BenchmarkVerification::Verified,
        comparability: BenchmarkComparability::Comparable,
        freshness: EvidenceFreshness::Fresh,
    });
    let mut quality = record(
        ProviderId::OpenRouter,
        "quality",
        CostClassification::VerifiedFree,
    );
    quality.benchmark = Some(BenchmarkEvidence {
        identity: "coding-v1".to_owned(),
        methodology: "synthetic".to_owned(),
        provenance: "fixture".to_owned(),
        score_milli: 900,
        measured_at_ms: 1,
        verification: BenchmarkVerification::Verified,
        comparability: BenchmarkComparability::Comparable,
        freshness: EvidenceFreshness::Fresh,
    });
    let quality_key = quality.key.clone();
    let fast_key = fast.key.clone();
    let mut registry = ModelRegistry::new(4);
    registry.register(fast).unwrap();
    registry.register(quality).unwrap();
    let mut quality_request = request(RoutingMode::QualityFirst);
    quality_request.benchmark_identity = Some("coding-v1".to_owned());
    assert_eq!(registry.route(&quality_request).selected, Some(quality_key));
    let mut preferred_request = quality_request;
    preferred_request.mode = RoutingMode::ExplicitPreferred;
    preferred_request.preferred_model = Some(fast_key.clone());
    assert_eq!(registry.route(&preferred_request).selected, Some(fast_key));
    registry.record_performance(
        ModelKey::new(ProviderId::Groq, "fast").unwrap(),
        PerformanceSample {
            ttft_ms: Some(10),
            output_tps_milli: Some(900),
            source: MetricSource::Observed,
            observed_at_ms: 1,
            freshness: EvidenceFreshness::Fresh,
        },
    );
    let mut speed_request = request(RoutingMode::SpeedFirst);
    speed_request.benchmark_identity = Some("coding-v1".to_owned());
    assert_eq!(
        registry.route(&speed_request).selected,
        Some(ModelKey::new(ProviderId::Groq, "fast").unwrap())
    );
    let repeat = registry.route(&request(RoutingMode::Balanced));
    assert_eq!(
        repeat.selected,
        Some(ModelKey::new(ProviderId::Groq, "fast").unwrap())
    );
}

#[test]
fn routing_reports_hard_filter_reasons_and_overflow() {
    let mut registry = ModelRegistry::new(4);
    let mut limited = record(
        ProviderId::Groq,
        "limited",
        CostClassification::VerifiedFree,
    );
    limited.output_limit = Some(2);
    registry.register(limited).unwrap();
    let mut too_large = request(RoutingMode::Balanced);
    too_large.output_tokens = 3;
    let decision = registry.route(&too_large);
    assert_eq!(decision.state, RoutingState::NoCompatibleModel);
    assert_eq!(
        decision.exclusions[0].reason,
        ExclusionReason::OutputExceeded
    );
    let mut overflow = request(RoutingMode::Balanced);
    overflow.input_tokens = u64::MAX;
    assert_eq!(
        registry.route(&overflow).state,
        RoutingState::InvalidRequest
    );
}

#[test]
fn go_and_zen_same_model_name_remain_distinct() {
    let go = ModelKey::new(ProviderId::OpenCodeGo, "fixture").unwrap();
    let zen = ModelKey::new(ProviderId::OpenCodeZen, "fixture").unwrap();
    assert_ne!(go, zen);
    assert_eq!(approved_provider_targets().len(), 6);
}
