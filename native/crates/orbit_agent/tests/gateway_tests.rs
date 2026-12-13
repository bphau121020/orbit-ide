use orbit_agent::RecoveryBudget;
use orbit_agent::{
    AiGateway, DispatchAuthorizer, DispatchContext, DispatchReceipt, DomainCoordinator,
    GatewayError, ProviderAdapter, ProviderError, ProviderRequest, StreamEvent, StreamEventKind,
};
use orbit_models::{
    AccessState, AttemptId, Availability, Capability, CostClassification, EventId,
    EvidenceFreshness, ModelKey, ModelRecord, ProviderId, ProviderTerms, QuotaObservation,
    QuotaScope, QuotaState, QuotaWindowKind, RequestId, RequestLifecycle, RoutingMode,
    RoutingRequest, TokenSource, TokenUsage,
};
use orbit_tasks::{ProjectId, TaskId, TaskSpec};
use std::collections::BTreeSet;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

struct RejectingAuthorizer;

impl DispatchAuthorizer for RejectingAuthorizer {
    fn set_context(&mut self, _context: DispatchContext) {}

    fn authorize(
        &mut self,
        _receipt: &DispatchReceipt,
        _request: &ProviderRequest,
        _context: DispatchContext,
        _now_ms: u64,
    ) -> Result<(), String> {
        Err("synthetic durable commit failure".to_owned())
    }

    fn mark_dispatch_boundary(
        &mut self,
        _receipt: &DispatchReceipt,
        _now_ms: u64,
    ) -> Result<(), String> {
        Ok(())
    }
}

struct CountingProvider {
    id: ProviderId,
    starts: Arc<AtomicUsize>,
}

impl ProviderAdapter for CountingProvider {
    fn provider(&self) -> ProviderId {
        self.id
    }

    fn start(&mut self, _request: &ProviderRequest) -> Result<(), ProviderError> {
        self.starts.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn cancel(&mut self, _attempt: AttemptId) -> Result<(), ProviderError> {
        Ok(())
    }
}

struct MockProvider {
    id: ProviderId,
    started: Vec<ProviderRequest>,
    cancelled: Vec<AttemptId>,
    start_error: Option<ProviderError>,
}

impl MockProvider {
    fn new(id: ProviderId) -> Self {
        Self {
            id,
            started: Vec::new(),
            cancelled: Vec::new(),
            start_error: None,
        }
    }
}

impl ProviderAdapter for MockProvider {
    fn provider(&self) -> ProviderId {
        self.id
    }

    fn start(&mut self, request: &ProviderRequest) -> Result<(), ProviderError> {
        self.started.push(request.clone());
        self.start_error.clone().map_or(Ok(()), Err)
    }

    fn cancel(&mut self, attempt: AttemptId) -> Result<(), ProviderError> {
        self.cancelled.push(attempt);
        Ok(())
    }
}

struct FailingProvider {
    id: ProviderId,
    error: ProviderError,
}

impl ProviderAdapter for FailingProvider {
    fn provider(&self) -> ProviderId {
        self.id
    }
    fn start(&mut self, _request: &ProviderRequest) -> Result<(), ProviderError> {
        Err(self.error.clone())
    }
    fn cancel(&mut self, _attempt: AttemptId) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn model() -> ModelRecord {
    let key = ModelKey::new(ProviderId::Groq, "mock").unwrap();
    let mut capabilities = BTreeSet::new();
    capabilities.insert(Capability::Chat);
    capabilities.insert(Capability::Streaming);
    ModelRecord {
        key,
        display_name: "Mock".into(),
        capabilities,
        context_limit: Some(4096),
        output_limit: Some(1024),
        access: AccessState::Authorized,
        provider_terms: ProviderTerms::Allowed,
        availability: Availability::Available,
        cost: CostClassification::VerifiedFree,
        cost_freshness: EvidenceFreshness::Fresh,
        benchmark: None,
        metadata_freshness: EvidenceFreshness::Fresh,
        metadata_provenance: "synthetic-test".into(),
    }
}

fn gateway() -> (AiGateway, ModelKey, TaskId) {
    gateway_with_provider_and_capacities(
        Box::new(MockProvider::new(ProviderId::Groq)),
        128,
        128,
        512,
    )
}

fn gateway_with_provider_and_capacities(
    provider: Box<dyn ProviderAdapter>,
    request_capacity: usize,
    reservation_capacity: usize,
    event_capacity: usize,
) -> (AiGateway, ModelKey, TaskId) {
    let key = model().key;
    let budget = RecoveryBudget {
        max_retries: 2,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: BTreeSet::new(),
    };
    let mut coordinator = DomainCoordinator::new(4, 8, 8, budget);
    coordinator.register_model(model()).unwrap();
    let task_id = TaskId(1);
    let spec = TaskSpec::new(task_id, ProjectId(1), "Gateway test", "test").unwrap();
    coordinator.create_task(spec, 1).unwrap();
    coordinator.start_task(task_id, 2).unwrap();
    let mut gateway = AiGateway::new_with_capacities(
        coordinator,
        request_capacity,
        reservation_capacity,
        event_capacity,
    );
    gateway.register_provider(provider).unwrap();
    (gateway, key, task_id)
}

fn gateway_with_record(record: ModelRecord) -> (AiGateway, ModelKey, TaskId) {
    let key = record.key.clone();
    let budget = RecoveryBudget {
        max_retries: 2,
        retries_used: 0,
        max_failovers: 1,
        failovers_used: 0,
        excluded_models: BTreeSet::new(),
    };
    let mut coordinator = DomainCoordinator::new(4, 8, 8, budget);
    coordinator.register_model(record).unwrap();
    let task_id = TaskId(1);
    let spec = TaskSpec::new(task_id, ProjectId(1), "Gateway test", "test").unwrap();
    coordinator.create_task(spec, 1).unwrap();
    coordinator.start_task(task_id, 2).unwrap();
    let mut gateway = AiGateway::new(coordinator);
    gateway
        .register_provider(Box::new(MockProvider::new(key.provider)))
        .unwrap();
    (gateway, key, task_id)
}

fn dispatch(
    gateway: &mut AiGateway,
    key: &ModelKey,
    task_id: TaskId,
) -> orbit_agent::DispatchReceipt {
    gateway
        .dispatch(
            task_id,
            key.clone(),
            "Xin chào\n世界".as_bytes().to_vec(),
            RoutingRequest {
                mode: RoutingMode::ExplicitPreferred,
                preferred_model: Some(key.clone()),
                ..RoutingRequest::default()
            },
            3,
        )
        .unwrap()
}

#[test]
fn durable_authorization_failure_makes_zero_provider_calls() {
    let starts = Arc::new(AtomicUsize::new(0));
    let (mut gateway, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(CountingProvider {
            id: ProviderId::Groq,
            starts: starts.clone(),
        }),
        128,
        128,
        512,
    );
    gateway.set_dispatch_authorizer(Box::new(RejectingAuthorizer));
    let result = gateway.dispatch(
        task_id,
        key.clone(),
        b"durable authorization".to_vec(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(
        result,
        Err(GatewayError::DispatchAuthorization(_))
    ));
    assert_eq!(starts.load(Ordering::SeqCst), 0);
}

#[test]
fn dispatch_revalidates_policy_and_keeps_logical_attempt_identity() {
    let (mut gateway, key, task_id) = gateway();
    let receipt = dispatch(&mut gateway, &key, task_id);
    assert_ne!(receipt.request_id, RequestId(0));
    assert_ne!(receipt.attempt_id, AttemptId(0));
    assert_ne!(receipt.network_attempt.value(), 0);
}

#[test]
fn dispatch_rejects_non_zero_cost_model_at_dispatch_time() {
    let mut record = model();
    record.cost = CostClassification::Paid;
    let (mut gateway, key, task_id) = gateway_with_record(record);
    let result = gateway.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(result, Err(GatewayError::DispatchRejected(_))));
}

#[test]
fn dispatch_revalidates_exhausted_quota() {
    let (mut gateway, key, task_id) = gateway();
    gateway.coordinator_mut().update_quota(QuotaObservation {
        scope: QuotaScope::Model(key.clone()),
        window: QuotaWindowKind::Daily,
        request_limit: Some(1),
        token_limit: Some(1),
        remaining_requests: Some(0),
        remaining_tokens: Some(0),
        reset_at_ms: None,
        observed_at_ms: 2,
        freshness: EvidenceFreshness::Fresh,
        state: QuotaState::Exhausted,
        provenance: "synthetic-test".into(),
    });
    let result = gateway.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(result, Err(GatewayError::DispatchRejected(_))));
}

#[test]
fn cancellation_waits_for_provider_event_before_release() {
    let (mut gateway, key, task_id) = gateway();
    let receipt = dispatch(&mut gateway, &key, task_id);
    gateway.request_cancellation(receipt.request_id, 4).unwrap();
    gateway
        .accept_event(StreamEvent {
            event_id: EventId(5),
            request_id: receipt.request_id,
            attempt_id: receipt.attempt_id,
            network_attempt: receipt.network_attempt,
            kind: StreamEventKind::Cancelled,
            observed_at_ms: 5,
        })
        .unwrap();
    assert_eq!(
        gateway.reservation(receipt.attempt_id).unwrap().state,
        orbit_agent::QuotaReservationState::Released
    );
}

#[test]
fn stale_and_duplicate_events_are_rejected_without_replaying_completion() {
    let (mut gateway, key, task_id) = gateway();
    let receipt = dispatch(&mut gateway, &key, task_id);
    let event = StreamEvent {
        event_id: EventId(1),
        request_id: receipt.request_id,
        attempt_id: receipt.attempt_id,
        network_attempt: receipt.network_attempt,
        kind: StreamEventKind::Chunk(b"ok".to_vec()),
        observed_at_ms: 4,
    };
    assert_eq!(
        gateway.accept_event(event.clone()).unwrap().lifecycle(),
        Some(RequestLifecycle::Streaming)
    );
    assert!(matches!(
        gateway.accept_event(event).unwrap(),
        orbit_agent::EventAcceptance::Duplicate
    ));
    let stale = StreamEvent {
        attempt_id: AttemptId(999),
        ..StreamEvent {
            event_id: EventId(2),
            request_id: receipt.request_id,
            attempt_id: receipt.attempt_id,
            network_attempt: receipt.network_attempt,
            kind: StreamEventKind::Chunk(Vec::new()),
            observed_at_ms: 5,
        }
    };
    assert!(matches!(
        gateway.accept_event(stale),
        Err(GatewayError::StaleEvent)
    ));
}

#[test]
fn completed_stream_reports_usage_and_performance() {
    let (mut gateway, key, task_id) = gateway();
    let receipt = dispatch(&mut gateway, &key, task_id);
    gateway
        .accept_event(StreamEvent {
            event_id: EventId(3),
            request_id: receipt.request_id,
            attempt_id: receipt.attempt_id,
            network_attempt: receipt.network_attempt,
            kind: StreamEventKind::Completed {
                usage: TokenUsage {
                    input_tokens: Some(2),
                    output_tokens: Some(8),
                    ..TokenUsage::default()
                },
                source: TokenSource::Reported,
                timing: Some(orbit_models::RequestTiming {
                    request_start: Duration::from_millis(0),
                    first_meaningful_output: Some(Duration::from_millis(100)),
                    last_meaningful_output: Some(Duration::from_millis(300)),
                    stream_completion: Some(Duration::from_millis(320)),
                }),
            },
            observed_at_ms: 320,
        })
        .unwrap();
    assert_eq!(
        gateway.coordinator().usage_summary().unwrap().output_tokens,
        Some(8)
    );
    assert_eq!(
        gateway.coordinator().performance_summary(&key).sample_count,
        1
    );
}

#[test]
fn unknown_outcome_holds_reservation_until_reconciliation() {
    let (mut gateway, key, task_id) = gateway();
    let receipt = dispatch(&mut gateway, &key, task_id);
    gateway
        .accept_event(StreamEvent {
            event_id: EventId(4),
            request_id: receipt.request_id,
            attempt_id: receipt.attempt_id,
            network_attempt: receipt.network_attempt,
            kind: StreamEventKind::OutcomeUnknown,
            observed_at_ms: 4,
        })
        .unwrap();
    assert_eq!(
        gateway.reservation(receipt.attempt_id).unwrap().state,
        orbit_agent::QuotaReservationState::OutcomeUnknown
    );
    gateway
        .reconcile_outcome(receipt.attempt_id, false, 5)
        .unwrap();
    assert_eq!(
        gateway.reservation(receipt.attempt_id).unwrap().state,
        orbit_agent::QuotaReservationState::Released
    );
}

#[test]
fn provider_rejection_removes_request_and_reservation() {
    let (mut gateway, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(FailingProvider {
            id: ProviderId::Groq,
            error: ProviderError::Rejected,
        }),
        128,
        128,
        512,
    );
    let result = gateway.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(
        result,
        Err(GatewayError::Provider(ProviderError::Rejected))
    ));
    assert!(gateway.reservation(AttemptId(1)).is_none());
}

#[test]
fn provider_transport_preserves_unknown_reservation() {
    let (mut gateway, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(FailingProvider {
            id: ProviderId::Groq,
            error: ProviderError::Transport,
        }),
        128,
        128,
        512,
    );
    let result = gateway.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(result, Err(GatewayError::OutcomeUnknown(_))));
    assert_eq!(
        gateway.reservation(AttemptId(1)).unwrap().state,
        orbit_agent::QuotaReservationState::OutcomeUnknown
    );
}

#[test]
fn dispatch_rejects_duplicate_and_capacity_before_provider_start() {
    let (mut gateway, key, task_id) = gateway();
    gateway
        .dispatch(
            task_id,
            key.clone(),
            Vec::new(),
            RoutingRequest {
                mode: RoutingMode::ExplicitPreferred,
                preferred_model: Some(key.clone()),
                ..RoutingRequest::default()
            },
            3,
        )
        .unwrap();
    let duplicate = gateway.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(duplicate, Err(GatewayError::DuplicateDispatch)));
    let (mut limited, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(MockProvider::new(ProviderId::Groq)),
        0,
        128,
        512,
    );
    let result = limited.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(
        result,
        Err(GatewayError::CapacityExceeded("requests"))
    ));
    let (mut limited, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(MockProvider::new(ProviderId::Groq)),
        128,
        0,
        512,
    );
    let result = limited.dispatch(
        task_id,
        key.clone(),
        Vec::new(),
        RoutingRequest {
            mode: RoutingMode::ExplicitPreferred,
            preferred_model: Some(key),
            ..RoutingRequest::default()
        },
        3,
    );
    assert!(matches!(
        result,
        Err(GatewayError::CapacityExceeded("reservations"))
    ));
}

#[test]
fn event_capacity_rejects_new_events_without_eviction() {
    let (mut gateway, key, task_id) = gateway_with_provider_and_capacities(
        Box::new(MockProvider::new(ProviderId::Groq)),
        128,
        128,
        1,
    );
    let receipt = dispatch(&mut gateway, &key, task_id);
    let event = StreamEvent {
        event_id: EventId(10),
        request_id: receipt.request_id,
        attempt_id: receipt.attempt_id,
        network_attempt: receipt.network_attempt,
        kind: StreamEventKind::Chunk(Vec::new()),
        observed_at_ms: 4,
    };
    gateway.accept_event(event.clone()).unwrap();
    assert!(matches!(
        gateway.accept_event(StreamEvent {
            event_id: EventId(11),
            ..event
        }),
        Err(GatewayError::CapacityExceeded("events"))
    ));
}
