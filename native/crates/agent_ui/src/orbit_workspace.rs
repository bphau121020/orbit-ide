use orbit_agent::RecoverySafetyState;
use orbit_core::LocalFirstPolicy;
use orbit_models::RequestLifecycle;
use orbit_tasks::QueueReadModel;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OrbitWorkspaceMode {
    Ask,
    Agent,
    Plan,
    Queue,
}

impl OrbitWorkspaceMode {
    pub(crate) const ALL: [Self; 4] = [Self::Ask, Self::Agent, Self::Plan, Self::Queue];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::Agent => "Agent",
            Self::Plan => "Plan",
            Self::Queue => "Queue",
        }
    }
}

pub(crate) struct OrbitAgentWorkspaceReadModel {
    pub(crate) mode: OrbitWorkspaceMode,
    pub(crate) hosted_ai_enabled: bool,
    pub(crate) background_execution_enabled: bool,
    pub(crate) task_queue: Option<QueueReadModel>,
    pub(crate) request_lifecycle: Option<RequestLifecycle>,
    pub(crate) recovery_state: Option<RecoverySafetyState>,
}

impl Default for OrbitAgentWorkspaceReadModel {
    fn default() -> Self {
        Self {
            mode: OrbitWorkspaceMode::Agent,
            hosted_ai_enabled: LocalFirstPolicy::hosted_ai_enabled(),
            background_execution_enabled: LocalFirstPolicy::background_execution_enabled(),
            task_queue: None,
            request_lifecycle: None,
            recovery_state: None,
        }
    }
}
