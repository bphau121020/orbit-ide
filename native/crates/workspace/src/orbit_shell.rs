use crate::{
    DockData, DockStructure, Workspace, WorkspaceId,
    dock::{Dock, DockPosition},
    welcome::{ShowWelcome, WelcomePage},
};
use agent_settings::AgentSettings;
use db::kvp::KeyValueStore;
use gpui::{Action, Entity, Global, Role, UpdateGlobal, WeakEntity};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use settings::{DockSide, PixelSetting, Settings, SettingsStore};
use std::collections::BTreeMap;
use ui::{ButtonLike, ContextMenu, PopoverMenu, Tooltip, prelude::*};
use util::ResultExt;
use zed_actions::{OpenSettings, assistant::FocusAgent, command_palette};

pub(super) const PROJECT: &str = "Project Panel";
const AGENT: &str = "AgentPanel";
const LAYOUT_KEY: &str = "orbit.workspace.layout.v1";

struct OrbitShell {
    zero_cost_lock: bool,
    telemetry_upload: bool,
}

impl Global for OrbitShell {}

pub fn init(zero_cost_lock: bool, telemetry_upload: bool, cx: &mut App) {
    cx.set_global(OrbitShell {
        zero_cost_lock,
        telemetry_upload,
    });
    SettingsStore::update_global(cx, |store, cx| {
        store.update_default_settings(cx, |defaults| {
            let project = defaults.project_panel.get_or_insert_default();
            project.dock = Some(DockSide::Left);
            project.default_width = Some(PixelSetting(240.));
            defaults.outline_panel.get_or_insert_default().dock = Some(DockSide::Left);
            defaults.git_panel.get_or_insert_default().dock = Some(settings::DockPosition::Left);
            defaults.collaboration_panel.get_or_insert_default().dock =
                Some(settings::DockPosition::Left);
            let agent = defaults.agent.get_or_insert_default();
            agent.dock = Some(settings::DockPosition::Right);
            agent.flexible = Some(false);
            agent.default_width = Some(PixelSetting(360.));
            agent.set_threads_sidebar_auto_open(Some(false));
            defaults.terminal.get_or_insert_default().default_height = Some(PixelSetting(200.));
        });
    });
}

pub fn enabled(cx: &App) -> bool {
    cx.has_global::<OrbitShell>()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
enum Mode {
    #[default]
    Coding,
    Agent,
    Management,
    Focus,
}

impl Mode {
    fn label(self) -> &'static str {
        match self {
            Self::Coding => "Coding",
            Self::Agent => "Agent",
            Self::Management => "Management",
            Self::Focus => "Focus",
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Layout {
    mode: Mode,
    expanded: bool,
    pin_agent: bool,
    saved: BTreeMap<Mode, DockStructure>,
}

impl Layout {
    pub(super) fn load(id: Option<WorkspaceId>, cx: &App) -> Self {
        let Some(id) = id.filter(|_| enabled(cx)) else {
            return Self::default();
        };
        KeyValueStore::global(cx)
            .scoped(LAYOUT_KEY)
            .read(&i64::from(id).to_string())
            .log_err()
            .flatten()
            .and_then(|json| serde_json::from_str(&json).log_err())
            .unwrap_or_default()
    }

    pub(super) fn uses_legacy_sizes(&self) -> bool {
        self.mode == Mode::Coding
    }

    pub(super) fn size_key(&self, key: &str) -> String {
        match self.mode {
            Mode::Coding => key.to_owned(),
            mode => format!("orbit:{}:{key}", mode.label()),
        }
    }

    fn switch_to(&mut self, mode: Mode, previous: DockStructure) -> Option<DockStructure> {
        self.saved.insert(self.mode, previous);
        self.mode = mode;
        self.saved.remove(&mode)
    }

    fn save(&self, id: Option<WorkspaceId>, cx: &App) {
        let (Some(id), Some(json)) = (id, serde_json::to_string(self).log_err()) else {
            return;
        };
        let kvp = KeyValueStore::global(cx);
        db::write_and_log(cx, move || async move {
            kvp.scoped(LAYOUT_KEY)
                .write(i64::from(id).to_string(), json)
                .await
        });
    }
}

#[derive(Clone, Copy)]
enum Route {
    Editor,
    Agent,
    Manage(ManagementPage),
    Welcome,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ManagementPage {
    Tasks,
    ModelIntelligence,
    Observatory,
    Providers,
    SkillsMcp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, Action)]
#[action(namespace = orbit)]
pub struct OpenManagement {
    pub page: ManagementPage,
}

#[derive(Default)]
pub struct AgentStatus {
    pub activity: Option<String>,
    pub task: Option<String>,
    pub model: Option<String>,
    pub page: Option<ManagementPage>,
}

struct AgentStatusProvider(fn(&Workspace, &App) -> Option<AgentStatus>);

impl Global for AgentStatusProvider {}

pub fn register_agent_status(cx: &mut App, read: fn(&Workspace, &App) -> Option<AgentStatus>) {
    cx.set_global(AgentStatusProvider(read));
}

fn agent_status(workspace: &Workspace, cx: &App) -> Option<AgentStatus> {
    (cx.try_global::<AgentStatusProvider>()?.0)(workspace, cx)
}

pub fn title_controls(
    workspace: WeakEntity<Workspace>,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    if !enabled(cx) {
        return None;
    }
    let entity = workspace.upgrade()?;
    let layout = &entity.read(cx).orbit_layout;
    let mode = layout.mode;
    let expanded = layout.expanded;
    let pinned = layout.pin_agent;
    let wide = window.bounds().size.width >= px(960.);
    let agent = AgentSettings::get_global(cx).enabled(cx)
        && entity.read(cx).panel_location(AGENT, cx).is_some();
    let picker = PopoverMenu::new("orbit-layout")
        .trigger(
            ButtonLike::new("workspace-mode")
                .aria_label(format!("Workspace mode: {}", mode.label()))
                .tab_index(0isize)
                .when(wide, |button| {
                    button.child(Label::new(mode.label()).size(LabelSize::Small))
                })
                .child(Icon::new(IconName::ChevronDown).size(IconSize::Small)),
        )
        .menu(move |window, cx| {
            let workspace = workspace.clone();
            Some(ContextMenu::build(window, cx, |mut menu, _, _| {
                for next in [Mode::Coding, Mode::Agent, Mode::Management, Mode::Focus] {
                    let workspace = workspace.clone();
                    menu = menu.toggleable_entry_disabled_when(
                        next.label(),
                        mode == next,
                        !agent && matches!(next, Mode::Agent | Mode::Management),
                        IconPosition::Start,
                        None,
                        move |window, cx| {
                            workspace
                                .update(cx, |ws, cx| {
                                    ws.switch_orbit_mode(next, window, cx);
                                })
                                .ok();
                        },
                    );
                }
                let rail = workspace.clone();
                menu.separator()
                    .toggleable_entry_disabled_when(
                        "Show activity labels",
                        expanded,
                        !wide,
                        IconPosition::Start,
                        None,
                        move |_, cx| {
                            rail.update(cx, |ws, cx| {
                                ws.orbit_layout.expanded = !expanded;
                                ws.orbit_layout.save(ws.database_id(), cx);
                                cx.notify();
                            })
                            .ok();
                        },
                    )
                    .toggleable_entry_disabled_when(
                        "Pin Agent across modes",
                        pinned,
                        !agent,
                        IconPosition::Start,
                        None,
                        move |window, cx| {
                            workspace
                                .update(cx, |ws, cx| {
                                    ws.orbit_layout.pin_agent = !pinned;
                                    if !pinned && ws.orbit_layout.mode != Mode::Focus {
                                        ws.reveal_orbit_panel(AGENT, window, cx);
                                    }
                                    ws.orbit_layout.save(ws.database_id(), cx);
                                    cx.notify();
                                })
                                .ok();
                        },
                    )
                    .separator()
                    .action("Toggle left dock", Box::new(crate::ToggleLeftDock))
                    .action("Toggle bottom dock", Box::new(crate::ToggleBottomDock))
                    .action("Toggle right dock", Box::new(crate::ToggleRightDock))
            }))
        })
        .anchor(gpui::Anchor::TopRight);
    Some(
        h_flex()
            .gap_1()
            .child(
                IconButton::new("orbit-palette", IconName::MagnifyingGlass)
                    .aria_label("Command Palette")
                    .tab_index(0isize)
                    .tooltip(Tooltip::text("Command Palette"))
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(command_palette::Toggle), cx)
                    }),
            )
            .child(picker)
            .into_any_element(),
    )
}

pub(super) fn status(
    multi_workspace: Option<&WeakEntity<crate::MultiWorkspace>>,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let shell = cx.try_global::<OrbitShell>()?;
    let width = window.bounds().size.width;
    let multi_workspace = multi_workspace.and_then(|mw| mw.upgrade());
    let workspace = multi_workspace
        .as_ref()
        .map(|mw| mw.read(cx).workspace().read(cx));
    let branch = workspace
        .filter(|_| width >= px(1280.))
        .and_then(|ws| ws.project.read(cx).active_repository(cx))
        .and_then(|repo| repo.read(cx).branch.as_ref().map(|b| b.name().to_owned()));
    let agent_hidden = AgentSettings::get_global(cx).enabled(cx)
        && workspace.is_some_and(|ws| {
            ws.panel_location(AGENT, cx).is_some_and(|(dock, index)| {
                let dock = dock.read(cx);
                !dock.is_open() || dock.active_panel_index() != Some(index)
            })
        });
    let agent = workspace
        .filter(|_| AgentSettings::get_global(cx).enabled(cx))
        .and_then(|ws| agent_status(ws, cx))
        .unwrap_or_default();
    let policy = if shell.zero_cost_lock {
        "Zero Cost Lock"
    } else {
        "Cost lock off"
    };
    let telemetry = if shell.telemetry_upload {
        "Telemetry on"
    } else {
        "Telemetry off"
    };
    Some(
        h_flex()
            .gap_1()
            .flex_shrink_0()
            .when_some(branch, |row, branch| {
                row.child(
                    Button::new(
                        "orbit-status-branch",
                        util::truncate_and_trailoff(&branch, 18),
                    )
                    .tab_index(0isize)
                    .start_icon(Icon::new(IconName::GitBranch).size(IconSize::XSmall))
                    .label_size(LabelSize::XSmall)
                    .tooltip(Tooltip::text(branch))
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(zed_actions::git::Branch), cx)
                    }),
                )
            })
            .when(agent_hidden, |row| {
                row.child(
                    ButtonLike::new("orbit-show-agent")
                        .aria_label("Show Orbit Agent")
                        .tab_index(0isize)
                        .child(Icon::new(IconName::Sparkle).size(IconSize::Small))
                        .when_some(
                            agent.activity.filter(|_| width >= px(1000.)),
                            |button, activity| {
                                button.child(
                                    Label::new(util::truncate_and_trailoff(&activity, 18))
                                        .size(LabelSize::XSmall),
                                )
                            },
                        )
                        .tooltip(Tooltip::text("Agent panel hidden · Show Orbit Agent"))
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(FocusAgent), cx)),
                )
            })
            .children(
                [
                    (
                        "orbit-status-task",
                        agent.task,
                        ManagementPage::Tasks,
                        1360.,
                    ),
                    (
                        "orbit-status-model",
                        agent.model,
                        ManagementPage::ModelIntelligence,
                        1540.,
                    ),
                ]
                .into_iter()
                .filter_map(|(id, value, page, min_width)| {
                    let value = value.filter(|v| !v.is_empty() && width >= px(min_width))?;
                    Some(
                        Button::new(id, util::truncate_and_trailoff(&value, 18))
                            .tab_index(0isize)
                            .label_size(LabelSize::XSmall)
                            .tooltip(Tooltip::text(value))
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(Box::new(OpenManagement { page }), cx)
                            }),
                    )
                }),
            )
            .child(
                ButtonLike::new("orbit-policy")
                    .aria_label(format!("{policy}, {telemetry}"))
                    .tab_index(0isize)
                    .tooltip(Tooltip::text(format!("{policy} · {telemetry}")))
                    .child(
                        Icon::new(if shell.zero_cost_lock {
                            IconName::Lock
                        } else {
                            IconName::LockOff
                        })
                        .size(IconSize::XSmall)
                        .color(Color::Muted),
                    )
                    .when(width >= px(1100.), |button| {
                        button.child(Label::new(policy).size(LabelSize::XSmall))
                    })
                    .when(width >= px(1440.), |button| {
                        button.child(
                            Label::new(telemetry)
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        )
                    })
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(OpenSettings), cx)),
            )
            .into_any_element(),
    )
}

impl Workspace {
    pub(super) fn orbit_activity_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let expanded = self.orbit_layout.expanded && window.bounds().size.width >= px(960.);
        let agent_enabled =
            AgentSettings::get_global(cx).enabled(cx) && self.panel_location(AGENT, cx).is_some();
        let agent_focused = self.all_docks().into_iter().any(|dock| {
            dock.read(cx).visible_panel().is_some_and(|panel| {
                panel.persistent_name() == AGENT
                    && panel.panel_focus_handle(cx).contains_focused(window, cx)
            })
        });
        let active_page = if agent_focused {
            agent_status(self, cx).and_then(|status| status.page)
        } else {
            None
        };
        let welcome = self.active_item_as::<WelcomePage>(cx).is_some()
            || (self.active_item(cx).is_none()
                && self.project.read(cx).visible_worktrees(cx).next().is_none()
                && self.active_pane.read(cx).should_display_welcome_page);
        let activity = |label: &'static str, icon, active: bool, available: bool, route: Route| {
            let color = if active { Color::Accent } else { Color::Muted };
            h_flex()
                .w_full()
                .flex_shrink_0()
                .h(px(50.))
                .px_2()
                .border_l_2()
                .border_color(if active {
                    cx.theme().colors().text_accent
                } else {
                    gpui::transparent_black()
                })
                .child(
                    ButtonLike::new(label)
                        .aria_label(label)
                        .tab_index(0isize)
                        .full_width()
                        .height(px(44.).into())
                        .toggle_state(active)
                        .disabled(!available)
                        .tooltip(Tooltip::text(if available {
                            label.to_owned()
                        } else {
                            format!("{label} unavailable")
                        }))
                        .child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .when(!expanded, |row| row.justify_center())
                                .child(
                                    Icon::new(icon)
                                        .size(IconSize::Custom(rems_from_px(20_f32)))
                                        .color(color),
                                )
                                .when(expanded, |row| {
                                    row.child(Label::new(label).size(LabelSize::Small).truncate())
                                }),
                        )
                        .on_click(cx.listener(move |workspace, _, window, cx| match route {
                            Route::Editor => workspace.show_orbit_editor(window, cx),
                            Route::Agent => window.dispatch_action(FocusAgent.boxed_clone(), cx),
                            Route::Manage(page) => {
                                window.dispatch_action(Box::new(OpenManagement { page }), cx)
                            }
                            Route::Welcome => window.dispatch_action(ShowWelcome.boxed_clone(), cx),
                            Route::Settings => {
                                window.dispatch_action(OpenSettings.boxed_clone(), cx)
                            }
                        })),
                )
        };
        let manage = |label, icon, page| {
            activity(
                label,
                icon,
                active_page == Some(page),
                agent_enabled,
                Route::Manage(page),
            )
        };
        v_flex()
            .id("orbit-activity")
            .role(Role::Toolbar)
            .aria_label("Workspace navigation")
            .flex_shrink_0()
            .w(px(if expanded { 184. } else { 44. }))
            .h_full()
            .py_1()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(cx.theme().colors().border)
            .bg(cx.theme().colors().panel_background)
            .child(activity(
                "Main Editor",
                IconName::FileTree,
                !welcome && !agent_focused,
                true,
                Route::Editor,
            ))
            .child(activity(
                "Agent Workspace",
                IconName::Sparkle,
                agent_focused && active_page.is_none(),
                agent_enabled,
                Route::Agent,
            ))
            .child(manage(
                "Task Workspace",
                IconName::ListTodo,
                ManagementPage::Tasks,
            ))
            .child(manage(
                "Model Intelligence",
                IconName::Server,
                ManagementPage::ModelIntelligence,
            ))
            .child(manage(
                "AI Observatory",
                IconName::GitGraph,
                ManagementPage::Observatory,
            ))
            .child(activity(
                "Welcome & Projects",
                IconName::FolderOpen,
                welcome && !agent_focused,
                true,
                Route::Welcome,
            ))
            .child(div().flex_1())
            .child(manage(
                "Provider Manager",
                IconName::BoltOutlined,
                ManagementPage::Providers,
            ))
            .child(manage(
                "Skills & MCP",
                IconName::Blocks,
                ManagementPage::SkillsMcp,
            ))
            .child(activity(
                "Settings",
                IconName::Settings,
                false,
                true,
                Route::Settings,
            ))
    }

    fn show_orbit_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_item_as::<WelcomePage>(cx).is_some() || self.active_item(cx).is_none() {
            let history = self.recently_activated_items(cx);
            let previous = self
                .items(cx)
                .filter(|item| item.downcast::<WelcomePage>().is_none())
                .max_by_key(|item| history.get(&item.item_id()).copied())
                .cloned();
            if let Some(item) = previous {
                self.activate_item(item.as_ref(), true, true, window, cx);
            } else if self.project.read(cx).visible_worktrees(cx).next().is_none() {
                window.dispatch_action(crate::Open::DEFAULT.boxed_clone(), cx);
                return;
            }
        }
        self.reveal_orbit_panel(PROJECT, window, cx);
        self.focus_center_pane(window, cx);
    }

    fn panel_location(&self, name: &str, cx: &App) -> Option<(Entity<Dock>, usize)> {
        self.all_docks().into_iter().find_map(|dock| {
            let index = dock.read(cx).panel_index_for_persistent_name(name, cx)?;
            Some((dock.clone(), index))
        })
    }

    fn reveal_orbit_panel(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((dock, index)) = self.panel_location(name, cx) else {
            return;
        };
        self.dismiss_zoomed_items_to_reveal(Some(dock.read(cx).position()), window, cx);
        dock.update(cx, |dock, cx| {
            dock.activate_panel(index, window, cx);
            dock.set_open(true, window, cx);
        });
        self.serialize_workspace(window, cx);
        cx.notify();
    }

    fn switch_orbit_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        if mode == self.orbit_layout.mode {
            return;
        }
        let previous = self.capture_dock_state(window, cx);
        let mut layout = self
            .orbit_layout
            .switch_to(mode, previous)
            .unwrap_or_else(|| {
                let mut layout = DockStructure::default();
                if mode == Mode::Coding
                    || (mode == Mode::Agent && window.bounds().size.width >= px(1024.))
                {
                    self.place_orbit_panel(PROJECT, &mut layout, cx);
                }
                if matches!(mode, Mode::Agent | Mode::Management) {
                    self.place_orbit_panel(AGENT, &mut layout, cx);
                }
                layout
            });
        if self.orbit_layout.pin_agent
            && mode != Mode::Focus
            && AgentSettings::get_global(cx).enabled(cx)
        {
            self.place_orbit_panel(AGENT, &mut layout, cx);
        }
        self.dismiss_zoomed_items_to_reveal(None, window, cx);
        for dock in self.all_docks() {
            dock.update(cx, |dock, cx| {
                dock.zoom_out(window, cx);
                dock.restore_orbit_sizes(self, window, cx);
            });
        }
        self.set_dock_structure(layout, window, cx);
        self.orbit_layout.save(self.database_id(), cx);
        self.focus_center_pane(window, cx);
        if mode == Mode::Management {
            window.dispatch_action(
                Box::new(OpenManagement {
                    page: ManagementPage::ModelIntelligence,
                }),
                cx,
            );
        }
        self.serialize_workspace(window, cx);
        cx.notify();
    }

    fn place_orbit_panel(&self, name: &str, layout: &mut DockStructure, cx: &App) {
        if let Some((dock, _)) = self.panel_location(name, cx) {
            let target = match dock.read(cx).position() {
                DockPosition::Left => &mut layout.left,
                DockPosition::Right => &mut layout.right,
                DockPosition::Bottom => &mut layout.bottom,
            };
            *target = DockData {
                visible: true,
                active_panel: Some(name.to_owned()),
                zoom: false,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_modes_round_trip_without_overwriting_coding_layout() {
        let mut layout = Layout {
            expanded: true,
            pin_agent: true,
            ..Layout::default()
        };
        let mut coding = DockStructure::default();
        coding.left.visible = true;
        coding.left.active_panel = Some(PROJECT.into());
        coding.bottom.visible = true;
        let mut agent = DockStructure::default();
        agent.right.visible = true;
        agent.right.active_panel = Some(AGENT.into());
        assert!(layout.switch_to(Mode::Agent, coding.clone()).is_none());
        assert!(layout.switch_to(Mode::Focus, agent.clone()).is_none());
        let json = serde_json::to_string(&layout).unwrap();
        let mut restored: Layout = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.mode, Mode::Focus);
        assert!(restored.expanded && restored.pin_agent);
        assert_eq!(
            restored.switch_to(Mode::Coding, DockStructure::default()),
            Some(coding.clone())
        );
        assert_eq!(restored.switch_to(Mode::Agent, coding), Some(agent));
    }

    #[test]
    fn panel_size_keys_are_distinct_and_preserve_existing_coding_sizes() {
        let mut layout = Layout::default();
        assert_eq!(layout.size_key(PROJECT), PROJECT);
        assert!(layout.uses_legacy_sizes());
        let mut keys = std::collections::BTreeSet::new();
        for mode in [Mode::Coding, Mode::Agent, Mode::Management, Mode::Focus] {
            layout.mode = mode;
            assert!(keys.insert(layout.size_key(AGENT)));
            assert!(keys.insert(layout.size_key(PROJECT)));
        }
        assert!(!layout.uses_legacy_sizes());
    }
}
