use crate::checkpoint::{ActionId, ExecutionAttemptId, LogicalTaskId};
use orbit_core::LocalFirstPolicy;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ToolKind {
    Read,
    Search,
    Write,
    Delete,
    Terminal,
    Git,
    Mcp,
    Network,
    Unknown,
}

impl ToolKind {
    pub const fn effect(self) -> crate::ToolEffect {
        match self {
            Self::Read | Self::Search => crate::ToolEffect::ReadOnly,
            Self::Write | Self::Delete => crate::ToolEffect::FileMutation,
            Self::Terminal => crate::ToolEffect::TerminalExecution,
            Self::Git | Self::Mcp | Self::Network => crate::ToolEffect::ExternalSideEffect,
            Self::Unknown => crate::ToolEffect::UnknownEffect,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PermissionDecision {
    Allow,
    RequireApproval,
    Deny,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PermissionReason {
    ScopedPermission,
    ExplicitApproval,
    MissingPolicyEvidence,
    UnknownAction,
    ScopeMismatch,
    ApprovalRequired,
    ApprovalMissing,
    ApprovalExpired,
    ApprovalReplayed,
    ApprovalMismatch,
    CancellationPending,
    OutcomeUnknown,
    LocalFirstPolicy,
    UntrustedContent,
    CapacityExceeded,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolRequest {
    pub task_id: LogicalTaskId,
    pub attempt_id: ExecutionAttemptId,
    pub action_id: ActionId,
    pub workspace: String,
    pub kind: ToolKind,
    pub target: String,
    pub untrusted_content: bool,
    pub cancellation_pending: bool,
    pub outcome_unknown: bool,
}

impl ToolRequest {
    pub fn new(
        task_id: LogicalTaskId,
        attempt_id: ExecutionAttemptId,
        action_id: ActionId,
        workspace: impl Into<String>,
        kind: ToolKind,
        target: impl Into<String>,
    ) -> Result<Self, PermissionError> {
        let workspace = workspace.into();
        let target = target.into();
        if workspace.trim().is_empty() || target.trim().is_empty() {
            return Err(PermissionError::EmptyScope);
        }
        Ok(Self {
            task_id,
            attempt_id,
            action_id,
            workspace,
            kind,
            target,
            untrusted_content: false,
            cancellation_pending: false,
            outcome_unknown: false,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolPermission {
    pub workspace: String,
    pub task_id: LogicalTaskId,
    pub kinds: BTreeSet<ToolKind>,
    pub approval_required: BTreeSet<ToolKind>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ApprovalId(ActionId);

impl ApprovalId {
    pub fn new(value: impl Into<String>) -> Result<Self, PermissionError> {
        Ok(Self(
            ActionId::new(value).map_err(|_| PermissionError::EmptyIdentity)?,
        ))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApprovalReceipt {
    pub id: ApprovalId,
    task_id: LogicalTaskId,
    attempt_id: ExecutionAttemptId,
    action_id: ActionId,
    workspace: String,
    kind: ToolKind,
    target: String,
    expires_at_ms: u64,
    used: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionAudit {
    pub task_id: LogicalTaskId,
    pub attempt_id: ExecutionAttemptId,
    pub action_id: ActionId,
    pub decision: PermissionDecision,
    pub reason: PermissionReason,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PermissionError {
    EmptyIdentity,
    EmptyScope,
    CapacityExceeded { capacity: usize },
    DuplicatePermission,
    DuplicateApproval,
    ApprovalNotFound,
}

impl fmt::Display for PermissionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentity => formatter.write_str("empty permission identity"),
            Self::EmptyScope => formatter.write_str("empty permission scope"),
            Self::CapacityExceeded { capacity } => {
                write!(formatter, "permission capacity exceeded: {capacity}")
            }
            Self::DuplicatePermission => formatter.write_str("duplicate permission"),
            Self::DuplicateApproval => formatter.write_str("duplicate approval"),
            Self::ApprovalNotFound => formatter.write_str("approval not found"),
        }
    }
}

impl std::error::Error for PermissionError {}

pub struct ToolPermissionEngine {
    permission_capacity: usize,
    approval_capacity: usize,
    audit_capacity: usize,
    permissions: BTreeMap<LogicalTaskId, ToolPermission>,
    approvals: BTreeMap<ApprovalId, ApprovalReceipt>,
    audit: VecDeque<PermissionAudit>,
}

impl ToolPermissionEngine {
    pub fn new(
        permission_capacity: usize,
        approval_capacity: usize,
        audit_capacity: usize,
    ) -> Self {
        Self {
            permission_capacity,
            approval_capacity,
            audit_capacity,
            permissions: BTreeMap::new(),
            approvals: BTreeMap::new(),
            audit: VecDeque::new(),
        }
    }

    pub fn grant(&mut self, permission: ToolPermission) -> Result<(), PermissionError> {
        if self.permissions.contains_key(&permission.task_id) {
            return Err(PermissionError::DuplicatePermission);
        }
        if self.permissions.len() >= self.permission_capacity {
            return Err(PermissionError::CapacityExceeded {
                capacity: self.permission_capacity,
            });
        }
        self.permissions.insert(permission.task_id, permission);
        Ok(())
    }

    pub fn issue_approval(
        &mut self,
        id: ApprovalId,
        request: &ToolRequest,
        expires_at_ms: u64,
    ) -> Result<(), PermissionError> {
        if self.approvals.contains_key(&id) {
            return Err(PermissionError::DuplicateApproval);
        }
        if self.approvals.len() >= self.approval_capacity {
            return Err(PermissionError::CapacityExceeded {
                capacity: self.approval_capacity,
            });
        }
        self.approvals.insert(
            id.clone(),
            ApprovalReceipt {
                id,
                task_id: request.task_id,
                attempt_id: request.attempt_id,
                action_id: request.action_id.clone(),
                workspace: request.workspace.clone(),
                kind: request.kind,
                target: request.target.clone(),
                expires_at_ms,
                used: false,
            },
        );
        Ok(())
    }

    pub fn revalidate(
        &mut self,
        request: &ToolRequest,
        approval: Option<&ApprovalId>,
        now_ms: u64,
    ) -> (PermissionDecision, PermissionReason) {
        let (decision, reason) = self.evaluate(request, approval, now_ms);
        self.record_audit(PermissionAudit {
            task_id: request.task_id,
            attempt_id: request.attempt_id,
            action_id: request.action_id.clone(),
            decision,
            reason,
        });
        (decision, reason)
    }

    pub fn audits(&self) -> impl Iterator<Item = &PermissionAudit> {
        self.audit.iter()
    }

    fn evaluate(
        &mut self,
        request: &ToolRequest,
        approval: Option<&ApprovalId>,
        now_ms: u64,
    ) -> (PermissionDecision, PermissionReason) {
        if request.kind == ToolKind::Unknown {
            return (PermissionDecision::Deny, PermissionReason::UnknownAction);
        }
        if request.cancellation_pending {
            return (
                PermissionDecision::Deny,
                PermissionReason::CancellationPending,
            );
        }
        if request.outcome_unknown {
            return (PermissionDecision::Deny, PermissionReason::OutcomeUnknown);
        }
        if request.untrusted_content && approval.is_none() {
            return (PermissionDecision::Deny, PermissionReason::UntrustedContent);
        }
        if matches!(request.kind, ToolKind::Network | ToolKind::Mcp)
            && !LocalFirstPolicy::auto_update_enabled()
        {
            return (PermissionDecision::Deny, PermissionReason::LocalFirstPolicy);
        }
        if let Some(permission) = self.permissions.get(&request.task_id) {
            if permission.workspace == request.workspace {
                if permission.kinds.contains(&request.kind) {
                    return (
                        PermissionDecision::Allow,
                        PermissionReason::ScopedPermission,
                    );
                }
                if permission.approval_required.contains(&request.kind) && approval.is_none() {
                    return (
                        PermissionDecision::RequireApproval,
                        PermissionReason::ApprovalRequired,
                    );
                }
            }
            if approval.is_none() {
                return (PermissionDecision::Deny, PermissionReason::ScopeMismatch);
            }
        } else if approval.is_none() {
            return (
                PermissionDecision::Deny,
                PermissionReason::MissingPolicyEvidence,
            );
        }
        let Some(approval_id) = approval else {
            return (
                PermissionDecision::RequireApproval,
                PermissionReason::ApprovalRequired,
            );
        };
        let Some(receipt) = self.approvals.get_mut(approval_id) else {
            return (PermissionDecision::Deny, PermissionReason::ApprovalMissing);
        };
        if receipt.used {
            return (PermissionDecision::Deny, PermissionReason::ApprovalReplayed);
        }
        if now_ms >= receipt.expires_at_ms {
            return (PermissionDecision::Deny, PermissionReason::ApprovalExpired);
        }
        if receipt.task_id != request.task_id
            || receipt.attempt_id != request.attempt_id
            || receipt.action_id != request.action_id
            || receipt.workspace != request.workspace
            || receipt.kind != request.kind
            || receipt.target != request.target
        {
            return (PermissionDecision::Deny, PermissionReason::ApprovalMismatch);
        }
        receipt.used = true;
        (
            PermissionDecision::Allow,
            PermissionReason::ExplicitApproval,
        )
    }

    fn record_audit(&mut self, audit: PermissionAudit) {
        if self.audit_capacity == 0 {
            return;
        }
        if self.audit.len() >= self.audit_capacity {
            self.audit.pop_front();
        }
        self.audit.push_back(audit);
    }
}
