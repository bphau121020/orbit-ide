use crate::agent_diff::OrbitDiffPane;
use gpui::{AnyElement, Context, TaskExt, WeakEntity, Window, prelude::*};
use orbit_agent::{GpuiRuntimeClient, PermissionAudit, PermissionDecision};
use orbit_core::LocalFirstPolicy;
use orbit_models::{
    ModelRecord, ModelRegistry, ObservatorySnapshot, ProviderId, RequestLifecycle, RoutingDecision,
};
use orbit_tasks::{QueueReadModel, TaskState};
use project::Project;
use ui::prelude::*;
use workspace::Workspace;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OrbitManagementPage {
    ModelIntelligence,
    Observatory,
    Tasks,
    Providers,
    SkillsMcp,
    Review,
}

impl OrbitManagementPage {
    pub(crate) const ALL: [Self; 6] = [
        Self::ModelIntelligence,
        Self::Observatory,
        Self::Tasks,
        Self::Providers,
        Self::SkillsMcp,
        Self::Review,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::ModelIntelligence => "Models",
            Self::Observatory => "Observatory",
            Self::Tasks => "Tasks",
            Self::Providers => "Providers",
            Self::SkillsMcp => "Skills / MCP",
            Self::Review => "Review",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ProviderState {
    PolicyRejected,
    Unverified,
}

impl ProviderState {
    const fn label(self) -> &'static str {
        match self {
            Self::PolicyRejected => "Policy rejected",
            Self::Unverified => "Unverified",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ProviderReadModel {
    id: ProviderId,
    state: ProviderState,
    configured: Option<bool>,
    adapter_available: Option<bool>,
}

pub(crate) struct OrbitManagementReadModel {
    pub(crate) model_records: Option<Vec<ModelRecord>>,
    pub(crate) routing_decision: Option<RoutingDecision>,
    pub(crate) observatory: Option<ObservatorySnapshot>,
    pub(crate) request_lifecycle: Option<RequestLifecycle>,
    pub(crate) task_queue: Option<QueueReadModel>,
    provider_records: Vec<ProviderReadModel>,
    pub(crate) permission_audits: Option<Vec<PermissionAudit>>,
    pub(crate) changes: Vec<orbit_agent::ChangeRecord>,
    pub(crate) skills: Vec<orbit_agent::SkillRecord>,
    pub(crate) mcp_servers: Vec<orbit_agent::McpServerRecord>,
    pub(crate) zero_cost_lock: bool,
}

impl Default for OrbitManagementReadModel {
    fn default() -> Self {
        Self::from_registry(None, None)
    }
}

impl OrbitManagementReadModel {
    pub(crate) fn from_runtime(runtime: &orbit_agent::RuntimeReadModel) -> Self {
        let mut read_model = Self::default();
        read_model.model_records = Some(runtime.models.clone());
        read_model.routing_decision = runtime.last_routing.clone();
        read_model.observatory = runtime.observatory.clone();
        read_model.request_lifecycle = runtime.request_lifecycle;
        read_model.task_queue = Some(runtime.task_queue.clone());
        read_model.permission_audits = Some(runtime.permission_audits.clone());
        read_model.changes = runtime.changes.clone();
        read_model.skills = runtime.skills.clone();
        read_model.mcp_servers = runtime.mcp_servers.clone();
        read_model
    }

    pub(crate) fn from_registry(
        registry: Option<&ModelRegistry>,
        routing_decision: Option<RoutingDecision>,
    ) -> Self {
        let policy_rejected = !LocalFirstPolicy::hosted_ai_enabled();
        Self {
            model_records: registry.map(|registry| registry.list().cloned().collect()),
            routing_decision,
            observatory: None,
            request_lifecycle: None,
            task_queue: None,
            provider_records: ProviderId::ALL
                .into_iter()
                .map(|id| ProviderReadModel {
                    id,
                    state: if policy_rejected {
                        ProviderState::PolicyRejected
                    } else {
                        ProviderState::Unverified
                    },
                    configured: None,
                    adapter_available: None,
                })
                .collect(),
            permission_audits: None,
            changes: Vec::new(),
            skills: Vec::new(),
            mcp_servers: Vec::new(),
            zero_cost_lock: LocalFirstPolicy::zero_cost_lock_enabled(),
        }
    }
}

pub(crate) struct OrbitManagementPanel {
    page: OrbitManagementPage,
    read_model: OrbitManagementReadModel,
    review_project: Option<gpui::Entity<Project>>,
    review_workspace: Option<WeakEntity<Workspace>>,
    review_runtime: Option<GpuiRuntimeClient>,
    review_workspace_root: Option<String>,
}

impl OrbitManagementPanel {
    pub(crate) fn new() -> Self {
        Self {
            page: OrbitManagementPage::ModelIntelligence,
            read_model: OrbitManagementReadModel::default(),
            review_project: None,
            review_workspace: None,
            review_runtime: None,
            review_workspace_root: None,
        }
    }

    pub(crate) fn configure_review(
        &mut self,
        project: gpui::Entity<Project>,
        workspace: WeakEntity<Workspace>,
        runtime: GpuiRuntimeClient,
        workspace_root: Option<String>,
    ) {
        self.review_project = Some(project);
        self.review_workspace = Some(workspace);
        self.review_runtime = Some(runtime);
        self.review_workspace_root = workspace_root;
    }

    pub(crate) fn update_from_runtime(&mut self, runtime: orbit_agent::RuntimeReadModel) {
        self.read_model = OrbitManagementReadModel::from_runtime(&runtime);
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .h_9()
            .flex_none()
            .gap_1()
            .px_2()
            .border_b_1()
            .border_color(cx.theme().colors().border_variant)
            .bg(cx.theme().colors().toolbar_background)
            .children(
                OrbitManagementPage::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(index, page)| {
                        Button::new(("orbit-management-page", index), page.label())
                            .label_size(LabelSize::Small)
                            .toggle_state(page == self.page)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.page = page;
                                cx.notify();
                            }))
                    }),
            )
    }

    fn render_empty(&self, title: &str, detail: &str) -> AnyElement {
        v_flex()
            .size_full()
            .gap_2()
            .p_4()
            .child(Label::new(title).size(LabelSize::Large))
            .child(
                Label::new(detail)
                    .size(LabelSize::Small)
                    .color(Color::Muted)
                    .truncate(),
            )
            .into_any_element()
    }

    fn render_models(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(records) = self.read_model.model_records.as_ref() else {
            return self.render_empty(
                "Model registry unavailable",
                "No runtime ModelRegistry snapshot is connected to the native event bridge.",
            );
        };

        if records.is_empty() {
            return self.render_empty(
                "No models registered",
                "Model identity and eligibility will appear after a verified registry snapshot.",
            );
        }

        let routing = self
            .read_model
            .routing_decision
            .as_ref()
            .map(routing_status_label)
            .unwrap_or_else(|| "Routing decision unavailable".to_owned());
        let mut content = v_flex().size_full().gap_2().p_3();
        content = content.child(
            Label::new(format!("Routing: {routing}"))
                .size(LabelSize::Small)
                .color(Color::Muted),
        );
        content = content.child(Label::new(if self.read_model.zero_cost_lock {
            "Zero-cost lock: enabled"
        } else {
            "Zero-cost lock: disabled"
        }));
        for record in records {
            let capabilities = if record.capabilities.is_empty() {
                "Unknown".to_owned()
            } else {
                record
                    .capabilities
                    .iter()
                    .map(|capability| format!("{capability:?}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let context_limit = record
                .context_limit
                .map_or_else(|| "Unknown".to_owned(), |value| value.to_string());
            let output_limit = record
                .output_limit
                .map_or_else(|| "Unknown".to_owned(), |value| value.to_string());
            content = content.child(
                v_flex()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(Label::new(format!("{} · {}", record.key.provider, record.key.model)))
                    .child(
                        Label::new(format!(
                            "Availability: {:?} · Access: {:?} · Cost: {:?}",
                            record.availability, record.access, record.cost
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    )
                    .child(
                        Label::new(format!(
                            "Context: {context_limit} · Output: {output_limit} · Capabilities: {capabilities}"
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    )
                    .child(Label::new(if self.read_model.zero_cost_lock {
                        if record.cost.zero_cost_eligible() {
                            "Zero-cost eligibility: eligible"
                        } else {
                            "Zero-cost eligibility: blocked"
                        }
                    } else {
                        "Zero-cost eligibility: policy not enforced"
                    }))
            );
        }
        content.into_any_element()
    }

    fn render_observatory(&self) -> AnyElement {
        let Some(snapshot) = self.read_model.observatory.as_ref() else {
            return self.render_empty(
                "No requests observed",
                "Usage, performance, quota and lifecycle metrics remain empty until a gateway event snapshot arrives.",
            );
        };
        let usage = &snapshot.usage;
        v_flex()
            .size_full()
            .gap_2()
            .p_3()
            .child(Label::new(format!(
                "Requests: {} · Attempts: {}",
                usage.retained_request_count, usage.retained_attempt_count
            )))
            .child(Label::new(format!(
                "Input tokens: {} · Output tokens: {} · Total: {}",
                option_value(usage.input_tokens),
                option_value(usage.output_tokens),
                option_value(usage.total_tokens)
            )))
            .child(Label::new(format!(
                "Performance models: {} · Quota observations: {} · Rate limits: {}",
                snapshot.performance.len(),
                snapshot.quota_observations.len(),
                snapshot.rate_limit_observations.len()
            )))
            .children(snapshot.performance.iter().map(|(model, summary)| {
                Label::new(format!(
                    "{} · TTFT: {} ms · output: {} milli-tokens/s · freshness: {:?}",
                    model,
                    option_value(summary.average_ttft_ms),
                    option_value(summary.average_output_tps_milli),
                    summary.freshness
                ))
                .size(LabelSize::Small)
                .color(Color::Muted)
            }))
            .child(Label::new(format!(
                "Lifecycle: {}",
                self.read_model.request_lifecycle.map_or_else(
                    || "No active request".to_owned(),
                    |lifecycle| format!("{lifecycle:?}"),
                )
            )))
            .into_any_element()
    }

    fn render_tasks(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(queue) = self.read_model.task_queue.as_ref() else {
            return self.render_empty(
                "Task queue unavailable",
                "No runtime QueueReadModel is connected; execution is not simulated by this view.",
            );
        };
        if queue.tasks.is_empty() {
            return self.render_empty("Task queue is empty", "No task snapshot is available.");
        }
        let mut content = v_flex().size_full().gap_1().p_3();
        for task in &queue.tasks {
            content = content.child(
                v_flex()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(Label::new(format!("{} · {}", task.id.0, task.title)))
                    .child(
                        Label::new(format!(
                            "{} · priority {:?} · dependencies {}/{} · actions {}",
                            task_state_label(task.state),
                            task.priority,
                            task.completed_dependency_count,
                            task.dependency_count,
                            task.actions.len()
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    ),
            );
        }
        content.into_any_element()
    }

    fn render_providers(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut content = v_flex().size_full().gap_1().p_3();
        for provider in &self.read_model.provider_records {
            let configured = provider
                .configured
                .map_or_else(|| "Unknown".to_owned(), |value| value.to_string());
            let adapter = provider
                .adapter_available
                .map_or_else(|| "Unknown".to_owned(), |value| value.to_string());
            content = content.child(
                v_flex()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(Label::new(provider.id.as_str()))
                    .child(
                        Label::new(format!(
                            "State: {} · Configured: {configured} · Adapter: {adapter}",
                            provider.state.label()
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    ),
            );
        }
        content.into_any_element()
    }

    fn render_skills_mcp(&self) -> AnyElement {
        let mut content = v_flex()
            .size_full()
            .gap_2()
            .p_3()
            .child(Label::new("Skills and MCP capability boundary"))
            .child(Label::new(if LocalFirstPolicy::mcp_enabled() {
                "MCP policy: enabled"
            } else {
                "MCP policy: unavailable by local-first policy"
            }))
            .child(Label::new(format!(
                "Discovered skills: {} · MCP servers: {}",
                self.read_model.skills.len(),
                self.read_model.mcp_servers.len()
            )));
        for skill in self.read_model.skills.iter().take(20) {
            content = content.child(
                Label::new(format!(
                    "Skill {} · enabled={} · trust={:?} · source={}",
                    skill.name,
                    skill.enabled,
                    skill.trust,
                    skill.skill_file.display()
                ))
                .size(LabelSize::Small)
                .color(Color::Muted),
            );
        }
        for server in self.read_model.mcp_servers.iter().take(20) {
            content = content.child(
                Label::new(format!(
                    "MCP {} · state={:?} · tools={}",
                    server.config.id,
                    server.state,
                    server.tools.len()
                ))
                .size(LabelSize::Small)
                .color(Color::Muted),
            );
        }
        match self.read_model.permission_audits.as_ref() {
            Some(audits) if audits.is_empty() => {
                content = content.child(
                    Label::new("Permission audit is empty")
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                );
            }
            Some(audits) => {
                content = content.child(Label::new(format!(
                    "Permission audit entries: {}",
                    audits.len()
                )));
                for audit in audits.iter().rev().take(5) {
                    content = content.child(
                        Label::new(format!(
                            "Task {} · {} · reason: {:?}",
                            audit.task_id.0,
                            permission_decision_label(audit.decision),
                            audit.reason
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    );
                }
            }
            None => {
                content = content.child(
                    Label::new("No permission audit available")
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                );
            }
        }
        content
            .child(
                Label::new(permission_summary())
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .into_any_element()
    }

    fn render_review(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.read_model.changes.is_empty() {
            return self.render_empty(
                "No durable changes",
                "Agent and user changes will appear here after native editor attribution is recorded.",
            );
        }
        let mut content = v_flex().size_full().gap_1().p_3();
        content = content.child(Label::new("Changed files").size(LabelSize::Large));
        for change in &self.read_model.changes {
            let change_for_open = change.clone();
            let can_open = self.review_project.is_some()
                && self.review_workspace.is_some()
                && self.review_runtime.is_some()
                && self.review_workspace_root.is_some();
            let has_diff_evidence = matches!(change.kind, orbit_agent::ChangeKind::Added)
                || change.original_content.is_some();
            content = content.child(
                v_flex()
                    .gap_1()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(Label::new(change.path.clone()))
                    .child(
                        Label::new(format!(
                            "{:?} · {:?} · {:?} · action {}",
                            change.origin,
                            change.kind,
                            change.disposition,
                            change.action_id.as_str()
                        ))
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    )
                    .child(
                        Label::new(if has_diff_evidence {
                            "Native BufferDiff review is available for this record"
                        } else {
                            "Native diff unavailable: original content evidence is missing"
                        })
                        .size(LabelSize::Small)
                        .color(Color::Muted),
                    )
                    .child(
                        Button::new(("orbit-open-review", change.id), "Open native diff")
                            .disabled(!can_open || !has_diff_evidence)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_change(change_for_open.clone(), window, cx);
                            })),
                    ),
            );
        }
        content.into_any_element()
    }

    fn open_change(
        &mut self,
        change: orbit_agent::ChangeRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(project), Some(workspace), Some(runtime), Some(workspace_root)) = (
            self.review_project.clone(),
            self.review_workspace.clone(),
            self.review_runtime.clone(),
            self.review_workspace_root.clone(),
        ) else {
            return;
        };
        OrbitDiffPane::deploy(
            change,
            project,
            workspace,
            runtime,
            workspace_root,
            window,
            cx,
        )
        .detach_and_log_err(cx);
    }

    fn render_content(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.page {
            OrbitManagementPage::ModelIntelligence => self.render_models(cx),
            OrbitManagementPage::Observatory => self.render_observatory(),
            OrbitManagementPage::Tasks => self.render_tasks(cx),
            OrbitManagementPage::Providers => self.render_providers(cx),
            OrbitManagementPage::SkillsMcp => self.render_skills_mcp(),
            OrbitManagementPage::Review => self.render_review(cx),
        }
    }
}

impl Render for OrbitManagementPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().colors().panel_background)
            .child(self.render_navigation(cx))
            .child(self.render_content(cx))
    }
}

fn option_value(value: Option<u64>) -> String {
    value.map_or_else(|| "Unknown".to_owned(), |value| value.to_string())
}

fn permission_summary() -> &'static str {
    if LocalFirstPolicy::background_execution_enabled() {
        "Automatic execution policy is enabled"
    } else {
        "Automatic execution is disabled; explicit approval boundaries remain required"
    }
}

fn permission_decision_label(decision: PermissionDecision) -> &'static str {
    match decision {
        PermissionDecision::Allow => "Allow",
        PermissionDecision::RequireApproval => "Require approval",
        PermissionDecision::Deny => "Deny",
    }
}

fn routing_status_label(decision: &RoutingDecision) -> String {
    match decision.selected.as_ref() {
        Some(model) => format!("Selected {model}"),
        None => format!(
            "{:?} ({} exclusions)",
            decision.state,
            decision.exclusions.len()
        ),
    }
}

fn task_state_label(state: TaskState) -> &'static str {
    match state {
        TaskState::Backlog => "Backlog",
        TaskState::Ready => "Ready",
        TaskState::Running => "Running",
        TaskState::WaitingApproval => "Waiting approval",
        TaskState::WaitingQuota => "Waiting quota",
        TaskState::Paused => "Paused",
        TaskState::Failed => "Failed",
        TaskState::Completed => "Completed",
        TaskState::Cancelled => "Cancelled",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orbit_agent::PermissionDecision;
    use orbit_models::{ExclusionReason, ModelExclusion, ModelKey, RoutingState};

    #[test]
    fn default_read_model_is_explicitly_unavailable() {
        let read_model = OrbitManagementReadModel::default();
        assert!(read_model.model_records.is_none());
        assert!(read_model.observatory.is_none());
        assert!(read_model.task_queue.is_none());
        assert!(read_model.permission_audits.is_none());
    }

    #[test]
    fn provider_targets_remain_exactly_scoped() {
        let read_model = OrbitManagementReadModel::default();
        let providers: Vec<_> = read_model
            .provider_records
            .iter()
            .map(|provider| provider.id)
            .collect();
        assert_eq!(providers, ProviderId::ALL);
    }

    #[test]
    fn routing_rejection_is_presented_without_reselection() {
        let model = ModelKey::new(ProviderId::Groq, "unavailable-model").unwrap();
        let decision = RoutingDecision {
            selected: None,
            state: RoutingState::NoCompatibleModel,
            exclusions: vec![ModelExclusion {
                model,
                reason: ExclusionReason::Unavailable,
            }],
            preferred: None,
        };
        assert_eq!(
            routing_status_label(&decision),
            "NoCompatibleModel (1 exclusions)"
        );
    }

    #[test]
    fn task_lifecycle_labels_preserve_terminal_states() {
        assert_eq!(
            task_state_label(TaskState::WaitingApproval),
            "Waiting approval"
        );
        assert_eq!(task_state_label(TaskState::Cancelled), "Cancelled");
        assert_eq!(task_state_label(TaskState::Completed), "Completed");
    }

    #[test]
    fn permission_decision_type_remains_domain_owned() {
        assert_eq!(
            permission_decision_label(PermissionDecision::RequireApproval),
            "Require approval"
        );
        assert_eq!(permission_decision_label(PermissionDecision::Deny), "Deny");
    }
}
