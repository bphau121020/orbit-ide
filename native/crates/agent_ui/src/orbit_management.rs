use crate::agent_diff::OrbitDiffPane;
use gpui::{AnyElement, Context, FocusHandle, TaskExt, WeakEntity, Window, prelude::*};
use orbit_agent::{
    AgentSessionId, GpuiRuntimeClient, McpServerState, PermissionAudit, PermissionDecision,
    RuntimeCommand, RuntimeCommandResult,
};
use orbit_core::LocalFirstPolicy;
use orbit_models::{
    AccessState, Availability, Capability, EvidenceFreshness, ModelKey, ModelRecord, ModelRegistry,
    ObservatorySnapshot, ProviderId, ProviderTerms, QuotaScope, QuotaState, RateLimitScope,
    RateLimitState, RequestLifecycle, RoutingDecision,
};
use orbit_tasks::{QueueReadModel, TaskState};
use project::Project;
use ui::prelude::*;
use workspace::Workspace;

gpui::actions!(orbit, [OpenOrbitControlCenter]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OrbitManagementPage {
    ModelIntelligence,
    Observatory,
    Tasks,
    Providers,
    SkillsMcp,
    Review,
    Settings,
}

impl OrbitManagementPage {
    pub(crate) const ALL: [Self; 7] = [
        Self::ModelIntelligence,
        Self::Observatory,
        Self::Tasks,
        Self::Providers,
        Self::SkillsMcp,
        Self::Review,
        Self::Settings,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::ModelIntelligence => "Models",
            Self::Observatory => "Observatory",
            Self::Tasks => "Tasks",
            Self::Providers => "Providers",
            Self::SkillsMcp => "Skills / MCP",
            Self::Review => "Review",
            Self::Settings => "Settings",
        }
    }
}

fn has_adapter(provider: ProviderId) -> bool {
    matches!(provider, ProviderId::Groq | ProviderId::OpenRouter)
}

struct ModelStatus {
    quota: Option<QuotaState>,
    blocked: Option<&'static str>,
}

impl ModelStatus {
    fn for_record(record: &ModelRecord, snapshot: Option<&ObservatorySnapshot>, now: u64) -> Self {
        let key = &record.key;
        let quota = snapshot
            .into_iter()
            .flat_map(|snapshot| &snapshot.quota_observations)
            .filter(|observation| match &observation.scope {
                QuotaScope::Account(_) => true,
                QuotaScope::Provider(id) => *id == key.provider,
                QuotaScope::Model(model) => model == key,
                QuotaScope::Shared(_) => false,
            })
            .map(|observation| observation.effective_state(now))
            .max_by_key(|state| match state {
                QuotaState::Available => 0,
                QuotaState::Unknown => 1,
                QuotaState::Stale => 2,
                QuotaState::Exhausted => 3,
            });
        let rate_limited = snapshot.is_some_and(|snapshot| {
            snapshot.rate_limit_observations.iter().any(|observation| {
                let applies = match &observation.scope {
                    RateLimitScope::Account(_) => true,
                    RateLimitScope::Provider(id) => *id == key.provider,
                    RateLimitScope::Model(model) => model == key,
                    RateLimitScope::Shared(_) => false,
                };
                applies && observation.effective_state(now) != RateLimitState::Clear
            })
        });
        let blocked = if !has_adapter(key.provider) {
            Some("Adapter unavailable")
        } else if record.availability != Availability::Available
            || record.access != AccessState::Authorized
            || record.provider_terms != ProviderTerms::Allowed
        {
            Some("Availability, access or terms unconfirmed")
        } else if !record.cost.zero_cost_eligible()
            || record.cost_freshness != EvidenceFreshness::Fresh
        {
            Some("Zero-cost evidence missing or stale")
        } else if record.metadata_freshness != EvidenceFreshness::Fresh
            || record.metadata_provenance.trim().is_empty()
        {
            Some("Model information missing or stale")
        } else if !record.capabilities.contains(&Capability::Chat) {
            Some("Chat capability unconfirmed")
        } else if record.context_limit.unwrap_or_default() == 0
            || record.output_limit.unwrap_or_default() == 0
        {
            Some("Token limits unconfirmed")
        } else if snapshot.is_none()
            || rate_limited
            || quota.is_some_and(|state| state != QuotaState::Available)
        {
            Some("Quota or rate limit needs review")
        } else {
            None
        };
        Self { quota, blocked }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(u64::MAX, |elapsed| elapsed.as_millis() as u64)
}

fn detail(text: impl Into<SharedString>) -> Label {
    Label::new(text).size(LabelSize::Small).color(Color::Muted)
}

fn policy_label(name: &str, enabled: bool) -> Label {
    let value = if enabled { "On" } else { "Off" };
    Label::new(format!("{name} · {value}")).size(LabelSize::Small)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ProviderReadModel {
    id: ProviderId,
    registered: usize,
    fixtures: usize,
}

pub(crate) struct OrbitManagementReadModel {
    selected_session: Option<AgentSessionId>,
    preferred_model: Option<ModelKey>,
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
        let mut read_model =
            Self::from_models(Some(runtime.models.clone()), runtime.last_routing.clone());
        if let Some(session) = runtime
            .sessions
            .iter()
            .find(|session| Some(session.id) == runtime.selected_session)
        {
            read_model.selected_session = Some(session.id);
            read_model.preferred_model = session.preferred_model.clone();
        }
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
        Self::from_models(
            registry.map(|registry| registry.list().cloned().collect()),
            routing_decision,
        )
    }

    fn from_models(
        model_records: Option<Vec<ModelRecord>>,
        routing_decision: Option<RoutingDecision>,
    ) -> Self {
        let mut provider_records = ProviderId::ALL.map(|id| ProviderReadModel {
            id,
            registered: 0,
            fixtures: 0,
        });
        for model in model_records.iter().flatten() {
            if let Some(provider) = provider_records
                .iter_mut()
                .find(|p| p.id == model.key.provider)
            {
                provider.registered += 1;
                provider.fixtures += usize::from(model.metadata_provenance == "offline-fixture");
            }
        }
        Self {
            selected_session: None,
            preferred_model: None,
            model_records,
            routing_decision,
            observatory: None,
            request_lifecycle: None,
            task_queue: None,
            provider_records: provider_records.into(),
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
    focus: Option<FocusHandle>,
    provider_filter: Option<ProviderId>,
    pending: bool,
    runtime_error: Option<&'static str>,
    read_model: OrbitManagementReadModel,
    review_project: Option<gpui::Entity<Project>>,
    review_workspace: Option<WeakEntity<Workspace>>,
    runtime: Option<GpuiRuntimeClient>,
    review_workspace_root: Option<String>,
}

impl OrbitManagementPanel {
    pub(crate) fn new() -> Self {
        Self {
            page: OrbitManagementPage::ModelIntelligence,
            focus: None,
            provider_filter: None,
            pending: false,
            runtime_error: None,
            read_model: OrbitManagementReadModel::default(),
            review_project: None,
            review_workspace: None,
            runtime: None,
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
        self.runtime = Some(runtime);
        self.review_workspace_root = workspace_root;
    }

    pub(crate) fn update_from_runtime(&mut self, runtime: orbit_agent::RuntimeReadModel) {
        self.read_model = OrbitManagementReadModel::from_runtime(&runtime);
        self.runtime_error = None;
    }

    pub(crate) fn show_page(&mut self, page: OrbitManagementPage, cx: &mut Context<Self>) {
        self.page = page;
        self.provider_filter = None;
        cx.notify();
    }

    fn refresh(
        &mut self,
        preference: Option<(AgentSessionId, Option<ModelKey>)>,
        cx: &mut Context<Self>,
    ) {
        let Some(runtime) = self.runtime.clone().filter(|_| !self.pending) else {
            return;
        };
        self.pending = true;
        self.runtime_error = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let snapshot = runtime
                        .inspect()
                        .map_err(|_| "Runtime unavailable. Retry refresh.")?;
                    let Some((session_id, model)) = preference else {
                        return Ok((snapshot, None));
                    };
                    if snapshot.selected_session != Some(session_id)
                        || model.as_ref().is_some_and(|key| {
                            !snapshot.models.iter().any(|record| {
                                &record.key == key
                                    && ModelStatus::for_record(
                                        record,
                                        snapshot.observatory.as_ref(),
                                        now_ms(),
                                    )
                                    .blocked
                                    .is_none()
                            })
                        })
                    {
                        return Ok((
                            snapshot,
                            Some("Session or model changed. Check the current selection."),
                        ));
                    }
                    let saved = matches!(
                        runtime.execute(RuntimeCommand::PreferModel { session_id, model }),
                        Ok(RuntimeCommandResult::ModelPreferenceUpdated)
                    );
                    let snapshot = runtime
                        .inspect()
                        .map_err(|_| "Preference unconfirmed. Refresh to check.")?;
                    Ok::<_, &'static str>((
                        snapshot,
                        (!saved).then_some("Could not update the session preference."),
                    ))
                })
                .await;
            this.update(cx, |this, cx| {
                this.pending = false;
                match result {
                    Ok((snapshot, message)) => {
                        this.update_from_runtime(snapshot);
                        this.runtime_error = message;
                    }
                    Err(message) => this.runtime_error = Some(message),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn render_header(&self, title: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .flex_none()
            .gap_1()
            .child(
                h_flex()
                    .flex_wrap()
                    .justify_between()
                    .child(Label::new(title).size(LabelSize::Large))
                    .child(
                        Button::new(
                            "orbit-management-refresh",
                            if self.pending {
                                "Updating…"
                            } else {
                                "Refresh"
                            },
                        )
                        .label_size(LabelSize::Small)
                        .disabled(self.pending || self.runtime.is_none())
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(None, cx))),
                    ),
            )
            .when_some(self.runtime_error, |view, message| {
                view.child(
                    Label::new(message)
                        .size(LabelSize::Small)
                        .color(Color::Error),
                )
            })
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .flex_wrap()
            .py_1()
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
                            .debug_selector(move || {
                                format!(
                                    "orbit-management-page-{}",
                                    page.label().to_ascii_lowercase()
                                )
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.show_page(page, cx);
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

    fn page_link(&self, page: OrbitManagementPage, cx: &mut Context<Self>) -> Button {
        Button::new(("orbit-management-link", page as usize), page.label())
            .label_size(LabelSize::Small)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.show_page(page, cx);
            }))
    }

    fn render_models(&self, cx: &mut Context<Self>) -> AnyElement {
        let model = &self.read_model;
        let mut content = v_flex()
            .id("orbit-model-catalog")
            .size_full()
            .overflow_y_scroll()
            .gap_2()
            .p_3()
            .child(self.render_header("Model catalog", cx))
            .child(policy_label("Zero Cost Lock", model.zero_cost_lock))
            .when_some(self.provider_filter, |view, provider| {
                view.child(
                    h_flex()
                        .flex_wrap()
                        .justify_between()
                        .child(Label::new(provider.as_str()))
                        .child(
                            Button::new("orbit-all-models", "All models")
                                .label_size(LabelSize::Small)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.show_page(OrbitManagementPage::ModelIntelligence, cx);
                                })),
                        ),
                )
            });
        let Some(records) = model.model_records.as_ref() else {
            return content
                .child(detail("Runtime snapshot unavailable."))
                .into_any_element();
        };
        if let Some(session) = model.selected_session {
            let preference = model
                .preferred_model
                .as_ref()
                .map_or_else(|| "No preference".to_owned(), ToString::to_string);
            content = content
                .child(Label::new(format!("Session {} · {preference}", session.0)))
                .when(model.preferred_model.is_some(), |view| {
                    view.child(
                        Button::new("orbit-clear-preference", "Clear preference")
                            .label_size(LabelSize::Small)
                            .disabled(self.pending || self.runtime.is_none())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.refresh(Some((session, None)), cx);
                            })),
                    )
                });
        } else {
            content = content.child(detail("Open an Agent session to choose a model."));
        }
        if let Some(routing) = &model.routing_decision {
            content = content.child(detail(format!(
                "Last route · {}",
                routing_status_label(routing)
            )));
        }
        let matches = |record: &&ModelRecord| {
            self.provider_filter
                .is_none_or(|provider| record.key.provider == provider)
        };
        let mut records = records.iter().filter(matches).peekable();
        if records.peek().is_none() {
            return content
                .child(detail(
                    "No registered models. Check provider setup in Control Center.",
                ))
                .child(self.page_link(OrbitManagementPage::Providers, cx))
                .into_any_element();
        }
        content = content.child(detail(
            "A preference applies to this session only. Sending requires separate authorization and quota checks.",
        ));
        let now = now_ms();
        for (index, record) in records.enumerate() {
            let status = ModelStatus::for_record(record, model.observatory.as_ref(), now);
            let quota = status
                .quota
                .map_or_else(|| "No data".to_owned(), |state| format!("{state:?}"));
            let preferred = model.preferred_model.as_ref() == Some(&record.key);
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
            content = content.child(
                v_flex()
                    .flex_none()
                    .gap_1()
                    .py_2()
                    .border_t_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(
                        h_flex()
                            .flex_wrap()
                            .justify_between()
                            .child(Label::new(record.key.provider.as_str()))
                            .when(record.metadata_provenance == "offline-fixture", |view| {
                                view.child(detail("Offline fixture"))
                            })
                            .when_some(model.selected_session, |view, session| {
                                let key = record.key.clone();
                                view.child(
                                    Button::new(
                                        ("orbit-session-model", index),
                                        if preferred { "Preferred" } else { "Prefer" },
                                    )
                                    .label_size(LabelSize::Small)
                                    .toggle_state(preferred)
                                    .disabled(
                                        preferred
                                            || self.pending
                                            || self.runtime.is_none()
                                            || status.blocked.is_some(),
                                    )
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.refresh(Some((session, Some(key.clone()))), cx);
                                        },
                                    )),
                                )
                            }),
                    )
                    .child(Label::new(record.key.model.to_string()))
                    .child(detail(format!(
                        "{:?} · Access {:?} · Terms {:?}",
                        record.availability, record.access, record.provider_terms
                    )))
                    .child(detail(format!(
                        "Cost {:?} ({:?}) · Quota {quota}",
                        record.cost, record.cost_freshness
                    )))
                    .child(detail(format!(
                        "Context {} · Output {} · Metadata {:?}",
                        option_value(record.context_limit),
                        option_value(record.output_limit),
                        record.metadata_freshness
                    )))
                    .child(detail(format!("Capabilities · {capabilities}")))
                    .when_some(status.blocked, |view, reason| {
                        view.child(
                            Label::new(reason)
                                .size(LabelSize::Small)
                                .color(Color::Warning),
                        )
                    }),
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

    fn render_providers(
        &self,
        focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let can_open = window.is_action_available_in(&OpenOrbitControlCenter, focus);
        let target = focus.clone();
        let mut content = v_flex()
            .id("orbit-provider-manager")
            .size_full()
            .overflow_y_scroll()
            .gap_2()
            .p_3()
            .child(self.render_header("Provider Manager", cx))
            .child(detail("Manage Orbit API keys in Control Center. Saving a key does not authorize requests."))
            .child(
                Button::new("orbit-providers-control-center", "Open Control Center")
                    .disabled(!can_open)
                    .debug_selector(|| "orbit-providers-control-center".to_owned())
                    .on_click(move |_, window, cx| {
                        target.dispatch_action(&OpenOrbitControlCenter, window, cx);
                    }),
            )
            .when(!can_open, |view| {
                view.child(detail("Control Center unavailable in this panel."))
            })
            .child(policy_label("Zero Cost Lock", self.read_model.zero_cost_lock))
            .child(detail("Registration does not verify a live connection."))
            .when(self.read_model.model_records.is_none(), |view| {
                view.child(detail("Runtime snapshot unavailable."))
            });

        for provider in self
            .read_model
            .provider_records
            .iter()
            .filter(|p| has_adapter(p.id))
        {
            let id = provider.id;
            let status = if self.read_model.model_records.is_none() {
                "Registration unknown".to_owned()
            } else if provider.registered == 0 {
                "No registered models".to_owned()
            } else if provider.fixtures > 0 {
                format!(
                    "{} registered · {} offline fixtures",
                    provider.registered, provider.fixtures
                )
            } else {
                format!(
                    "{} registered · Live status unverified",
                    provider.registered
                )
            };
            content = content.child(
                v_flex()
                    .flex_none()
                    .gap_1()
                    .py_2()
                    .border_t_1()
                    .border_color(cx.theme().colors().border_variant)
                    .child(
                        h_flex()
                            .flex_wrap()
                            .justify_between()
                            .child(Label::new(id.as_str()))
                            .when(provider.registered > 0, |view| {
                                view.child(
                                    Button::new(
                                        ("orbit-provider-models", id as usize),
                                        "View models",
                                    )
                                    .label_size(LabelSize::Small)
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.provider_filter = Some(id);
                                            this.page = OrbitManagementPage::ModelIntelligence;
                                            cx.notify();
                                        },
                                    )),
                                )
                            }),
                    )
                    .child(detail(status)),
            );
        }
        let unavailable = self
            .read_model
            .provider_records
            .iter()
            .filter(|provider| !has_adapter(provider.id))
            .map(|provider| provider.id.as_str())
            .collect::<Vec<_>>();
        content
            .when(!unavailable.is_empty(), |view| {
                view.child(Label::new("Adapter unavailable"))
                    .child(detail(unavailable.join(" · ")))
            })
            .into_any_element()
    }

    fn render_settings(
        &self,
        focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let settings = [
            ("Appearance", None),
            ("Editor", None),
            ("Agent panel", Some("agent.dock")),
            ("Notifications", Some("agent.notify_when_agent_waiting")),
            ("Workspace trust", Some("session.trust_all_projects")),
        ];
        let mut content = v_flex()
            .id("orbit-management-settings")
            .size_full()
            .overflow_y_scroll()
            .p_3()
            .gap_2()
            .child(Label::new("Settings").size(LabelSize::Large))
            .child(detail(
                "Open the built-in settings editor. Notifications apply to the built-in agent.",
            ));

        for (index, (title, path)) in settings.into_iter().enumerate() {
            let action: Box<dyn gpui::Action> = match path {
                Some(path) => Box::new(zed_actions::OpenSettingsAt {
                    path: path.to_owned(),
                    target: None,
                }),
                None => Box::new(zed_actions::OpenSettingsPage {
                    page: title.to_owned(),
                    target: None,
                }),
            };
            let available = window.is_action_available_in(action.as_ref(), focus);
            let target = focus.clone();
            content = content.child(
                h_flex()
                    .flex_none()
                    .flex_wrap()
                    .justify_between()
                    .child(Label::new(title))
                    .child(
                        Button::new(
                            ("orbit-native-setting", index),
                            if available { "Open" } else { "Unavailable" },
                        )
                        .label_size(LabelSize::Small)
                        .disabled(!available)
                        .on_click(move |_, window, cx| {
                            target.dispatch_action(action.as_ref(), window, cx);
                        }),
                    ),
            );
        }

        content
            .child(Label::new("Orbit Agent"))
            .child(detail(
                "Choose a session model, manage providers or inspect local tools.",
            ))
            .child(
                h_flex()
                    .flex_none()
                    .flex_wrap()
                    .gap_1()
                    .child(self.page_link(OrbitManagementPage::Providers, cx))
                    .child(self.page_link(OrbitManagementPage::ModelIntelligence, cx))
                    .child(self.page_link(OrbitManagementPage::SkillsMcp, cx)),
            )
            .child(Label::new("Privacy & security"))
            .child(detail("Orbit local-first policy · Read only"))
            .children([
                policy_label("Zero Cost Lock", self.read_model.zero_cost_lock),
                policy_label("Hosted AI", LocalFirstPolicy::hosted_ai_enabled()),
                policy_label("Cloud", LocalFirstPolicy::cloud_enabled()),
                policy_label(
                    "Telemetry upload",
                    LocalFirstPolicy::telemetry_upload_enabled(),
                ),
                policy_label("Crash upload", LocalFirstPolicy::crash_upload_enabled()),
                policy_label("Web search", LocalFirstPolicy::web_search_enabled()),
                policy_label("External MCP", LocalFirstPolicy::mcp_enabled()),
                policy_label(
                    "Background execution",
                    LocalFirstPolicy::background_execution_enabled(),
                ),
            ])
            .into_any_element()
    }

    fn render_skills_mcp(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut content = v_flex()
            .id("orbit-skills-mcp")
            .size_full()
            .overflow_y_scroll()
            .gap_2()
            .p_3()
            .child(self.render_header("Skills / MCP", cx))
            .child(policy_label(
                "External MCP",
                LocalFirstPolicy::mcp_enabled(),
            ))
            .child(detail("Isolated local calls require approval."));
        let Some(audits) = &self.read_model.permission_audits else {
            return content
                .child(detail("Runtime snapshot unavailable."))
                .into_any_element();
        };
        content = content.child(Label::new(format!(
            "Skills · {}",
            self.read_model.skills.len()
        )));
        if self.read_model.skills.is_empty() {
            content = content.child(detail("No skills discovered."));
        }
        for skill in &self.read_model.skills {
            let state = if skill.enabled { "Enabled" } else { "Disabled" };
            content = content.child(detail(format!(
                "{} · {state} · Trust {:?}",
                skill.name, skill.trust
            )));
        }
        content = content.child(Label::new(format!(
            "MCP servers · {}",
            self.read_model.mcp_servers.len()
        )));
        if self.read_model.mcp_servers.is_empty() {
            content = content.child(detail("No MCP servers registered."));
        }
        for server in &self.read_model.mcp_servers {
            content = content.child(detail(format!(
                "{} · {} · {} tools",
                server.config.id,
                mcp_state_label(&server.state),
                server.tools.len()
            )));
        }
        content
            .child(Label::new(format!("Permission audit · {}", audits.len())))
            .children(audits.iter().rev().take(5).map(|audit| {
                detail(format!(
                    "Task {} · {} · {:?}",
                    audit.task_id.0,
                    permission_decision_label(audit.decision),
                    audit.reason
                ))
            }))
            .child(detail(permission_summary()))
            .into_any_element()
    }

    fn render_review(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.read_model.changes.is_empty() {
            return self.render_empty(
                "No durable changes",
                "Agent and user changes will appear here after native editor attribution is recorded.",
            );
        }
        let mut content = v_flex()
            .id("orbit-review-files")
            .size_full()
            .overflow_y_scroll()
            .gap_1()
            .p_3();
        content = content.child(Label::new("Changed files").size(LabelSize::Large));
        for (index, change) in self.read_model.changes.iter().enumerate() {
            let change_for_open = change.clone();
            let can_open = self.review_project.is_some()
                && self.review_workspace.is_some()
                && self.runtime.is_some()
                && self.review_workspace_root.is_some();
            let has_diff_evidence = matches!(change.kind, orbit_agent::ChangeKind::Added)
                || change.original_content.is_some();
            content = content.child(
                v_flex()
                    .flex_none()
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
                            .debug_selector(move || format!("orbit-open-review-{index}"))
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
            self.runtime.clone(),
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

    fn render_content(
        &self,
        focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.page {
            OrbitManagementPage::ModelIntelligence => self.render_models(cx),
            OrbitManagementPage::Observatory => self.render_observatory(),
            OrbitManagementPage::Tasks => self.render_tasks(cx),
            OrbitManagementPage::Providers => self.render_providers(focus, window, cx),
            OrbitManagementPage::SkillsMcp => self.render_skills_mcp(cx),
            OrbitManagementPage::Review => self.render_review(cx),
            OrbitManagementPage::Settings => self.render_settings(focus, window, cx),
        }
    }
}

impl Render for OrbitManagementPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        if !focus.is_rendered(window) {
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        v_flex()
            .track_focus(&focus)
            .w_full()
            .flex_1()
            .min_h_0()
            .bg(cx.theme().colors().panel_background)
            .child(self.render_navigation(cx))
            .child(self.render_content(&focus, window, cx))
    }
}

fn option_value(value: Option<u64>) -> String {
    value.map_or_else(|| "Unknown".to_owned(), |value| value.to_string())
}

fn mcp_state_label(state: &McpServerState) -> &'static str {
    match state {
        McpServerState::Disabled => "Disabled",
        McpServerState::Disconnected => "Disconnected",
        McpServerState::Connecting => "Connecting",
        McpServerState::Ready => "Ready",
        McpServerState::Error(_) => "Error",
        McpServerState::Unsupported(_) => "Unsupported",
        McpServerState::AuthRequired => "Authorization required",
    }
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
    use orbit_models::{
        CostClassification, ExclusionReason, ModelExclusion, QuotaObservation, QuotaWindowKind,
        RoutingState,
    };

    fn fixture() -> ModelRecord {
        let mut record =
            ModelRecord::unverified(ModelKey::new(ProviderId::Groq, "fixture").unwrap());
        record.metadata_provenance = "offline-fixture".into();
        record.metadata_freshness = EvidenceFreshness::Fresh;
        record.availability = Availability::Available;
        record.access = AccessState::Authorized;
        record.provider_terms = ProviderTerms::Allowed;
        record.cost = CostClassification::VerifiedFree;
        record.cost_freshness = EvidenceFreshness::Fresh;
        record.capabilities.insert(Capability::Chat);
        record.context_limit = Some(4096);
        record.output_limit = Some(512);
        record
    }

    fn observatory() -> ObservatorySnapshot {
        ObservatorySnapshot {
            usage: Default::default(),
            performance: Default::default(),
            quota_observations: Vec::new(),
            rate_limit_observations: Vec::new(),
        }
    }

    #[test]
    fn model_preference_requires_current_zero_cost_chat_evidence() {
        let snapshot = observatory();
        let mut record = fixture();
        let blocked = |record: &ModelRecord| {
            ModelStatus::for_record(record, Some(&snapshot), 1)
                .blocked
                .is_some()
        };
        assert!(!blocked(&record));
        assert!(ModelStatus::for_record(&record, None, 1).blocked.is_some());
        record.cost = CostClassification::Paid;
        assert!(blocked(&record));
        record.cost = CostClassification::VerifiedFree;
        record.cost_freshness = EvidenceFreshness::Stale;
        assert!(blocked(&record));
        record.cost_freshness = EvidenceFreshness::Fresh;
        record.capabilities.clear();
        assert!(blocked(&record));
    }

    #[test]
    fn quota_is_scoped_and_never_inferred_from_model_registration() {
        let mut snapshot = observatory();
        let record = fixture();
        snapshot.quota_observations.push(QuotaObservation {
            scope: QuotaScope::Provider(ProviderId::OpenRouter),
            window: QuotaWindowKind::Daily,
            request_limit: None,
            token_limit: None,
            remaining_requests: Some(0),
            remaining_tokens: None,
            reset_at_ms: Some(20),
            observed_at_ms: 1,
            freshness: EvidenceFreshness::Fresh,
            state: QuotaState::Available,
            provenance: "offline-fixture".into(),
        });
        assert_eq!(
            ModelStatus::for_record(&record, Some(&snapshot), 10).quota,
            None
        );
        snapshot.quota_observations[0].scope = QuotaScope::Model(record.key.clone());
        let status = ModelStatus::for_record(&record, Some(&snapshot), 10);
        assert_eq!(status.quota, Some(QuotaState::Exhausted));
        assert!(status.blocked.is_some());
        let status = ModelStatus::for_record(&record, Some(&snapshot), 20);
        assert_eq!(status.quota, Some(QuotaState::Stale));
        assert!(status.blocked.is_some());
    }

    #[test]
    fn provider_summary_counts_fixtures_independently_of_registration_order() {
        let other = ModelRecord::unverified(ModelKey::new(ProviderId::Groq, "other").unwrap());
        let model = OrbitManagementReadModel::from_models(Some(vec![other, fixture()]), None);
        let provider = model
            .provider_records
            .iter()
            .find(|provider| provider.id == ProviderId::Groq)
            .unwrap();
        assert_eq!((provider.registered, provider.fixtures), (2, 1));
    }

    #[test]
    fn mcp_status_omits_transport_details() {
        assert_eq!(
            mcp_state_label(&McpServerState::Error("internal details".into())),
            "Error"
        );
        assert_eq!(
            mcp_state_label(&McpServerState::Unsupported("internal details".into())),
            "Unsupported"
        );
    }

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
