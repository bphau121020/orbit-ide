use orbit_agent::{
    ActionId, ApprovalId, ExecutionAttemptId, PermissionDecision, PermissionReason, ToolKind,
    ToolPermission, ToolPermissionEngine, ToolRequest,
};
use orbit_tasks::TaskId;
use std::collections::BTreeSet;

fn request(task: u64, sequence: u64, action: &str, kind: ToolKind) -> ToolRequest {
    ToolRequest::new(
        TaskId(task),
        ExecutionAttemptId {
            task_id: TaskId(task),
            sequence,
        },
        ActionId::new(action).unwrap(),
        "workspace",
        kind,
        "target",
    )
    .unwrap()
}

fn permission(task: u64, kinds: &[ToolKind]) -> ToolPermission {
    ToolPermission {
        workspace: "workspace".into(),
        task_id: TaskId(task),
        kinds: kinds.iter().copied().collect::<BTreeSet<_>>(),
        approval_required: BTreeSet::new(),
    }
}

#[test]
fn unknown_and_missing_policy_default_to_safe_decisions() {
    let mut engine = ToolPermissionEngine::new(2, 2, 4);
    assert_eq!(
        engine.revalidate(&request(1, 1, "unknown", ToolKind::Unknown), None, 1),
        (PermissionDecision::Deny, PermissionReason::UnknownAction)
    );
    assert_eq!(
        engine.revalidate(&request(1, 1, "read", ToolKind::Read), None, 1),
        (
            PermissionDecision::Deny,
            PermissionReason::MissingPolicyEvidence
        )
    );
}

#[test]
fn permission_is_scoped_to_task_workspace_and_kind() {
    let mut engine = ToolPermissionEngine::new(2, 2, 4);
    engine.grant(permission(1, &[ToolKind::Read])).unwrap();
    assert_eq!(
        engine
            .revalidate(&request(1, 1, "read", ToolKind::Read), None, 1)
            .0,
        PermissionDecision::Allow
    );
    assert_eq!(
        engine
            .revalidate(&request(2, 1, "read", ToolKind::Read), None, 1)
            .0,
        PermissionDecision::Deny
    );
}

#[test]
fn scoped_sensitive_action_requires_explicit_approval() {
    let mut engine = ToolPermissionEngine::new(2, 2, 4);
    engine
        .grant(ToolPermission {
            workspace: "workspace".into(),
            task_id: TaskId(1),
            kinds: BTreeSet::new(),
            approval_required: [ToolKind::Write].into_iter().collect(),
        })
        .unwrap();
    let action = request(1, 1, "write", ToolKind::Write);
    assert_eq!(
        engine.revalidate(&action, None, 1),
        (
            PermissionDecision::RequireApproval,
            PermissionReason::ApprovalRequired
        )
    );
}

#[test]
fn approval_is_bound_once_and_rejects_replay_expiry_and_mismatch() {
    let mut engine = ToolPermissionEngine::new(2, 4, 8);
    let action = request(1, 3, "write", ToolKind::Write);
    let approval = ApprovalId::new("approval-1").unwrap();
    engine
        .issue_approval(approval.clone(), &action, 10)
        .unwrap();
    assert_eq!(
        engine.revalidate(&action, Some(&approval), 9).0,
        PermissionDecision::Allow
    );
    assert_eq!(
        engine.revalidate(&action, Some(&approval), 9).1,
        PermissionReason::ApprovalReplayed
    );
    let expired = request(1, 4, "delete", ToolKind::Delete);
    let expired_id = ApprovalId::new("approval-2").unwrap();
    engine
        .issue_approval(expired_id.clone(), &expired, 10)
        .unwrap();
    assert_eq!(
        engine.revalidate(&expired, Some(&expired_id), 10).1,
        PermissionReason::ApprovalExpired
    );
    let mismatch_id = ApprovalId::new("approval-3").unwrap();
    engine
        .issue_approval(mismatch_id.clone(), &action, 20)
        .unwrap();
    assert_eq!(
        engine.revalidate(&expired, Some(&mismatch_id), 11).1,
        PermissionReason::ApprovalMismatch
    );
}

#[test]
fn policy_cancellation_unknown_outcome_and_untrusted_content_override_approval() {
    let mut engine = ToolPermissionEngine::new(2, 4, 4);
    let mut action = request(1, 1, "terminal", ToolKind::Terminal);
    let approval = ApprovalId::new("approval").unwrap();
    engine
        .issue_approval(approval.clone(), &action, 20)
        .unwrap();
    action.cancellation_pending = true;
    assert_eq!(
        engine.revalidate(&action, Some(&approval), 1).1,
        PermissionReason::CancellationPending
    );
    action.cancellation_pending = false;
    action.outcome_unknown = true;
    assert_eq!(
        engine.revalidate(&action, Some(&approval), 1).1,
        PermissionReason::OutcomeUnknown
    );
    action.outcome_unknown = false;
    action.untrusted_content = true;
    assert_eq!(
        engine.revalidate(&action, None, 1).1,
        PermissionReason::UntrustedContent
    );
    let network = request(1, 2, "network", ToolKind::Network);
    assert_eq!(
        engine.revalidate(&network, Some(&approval), 1).1,
        PermissionReason::LocalFirstPolicy
    );
}

#[test]
fn capacities_bound_permission_approval_and_audit_state() {
    let mut engine = ToolPermissionEngine::new(1, 1, 1);
    engine.grant(permission(1, &[ToolKind::Read])).unwrap();
    assert!(engine.grant(permission(2, &[ToolKind::Read])).is_err());
    let action = request(1, 1, "write", ToolKind::Write);
    engine
        .issue_approval(ApprovalId::new("one").unwrap(), &action, 20)
        .unwrap();
    assert!(
        engine
            .issue_approval(ApprovalId::new("two").unwrap(), &action, 20)
            .is_err()
    );
    engine.revalidate(&action, None, 1);
    engine.revalidate(&action, None, 1);
    assert_eq!(engine.audits().count(), 1);
}
