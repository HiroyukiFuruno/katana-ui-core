use super::actions::{WorkspaceTabBarAction, WorkspaceTabGroupTarget};
use super::bar::WorkspaceTabBar;
use super::events::WorkspaceTabBarEvent;
use super::identifiers::{WorkspaceTabGroupId, WorkspaceTabId};
use super::options::{WorkspaceTab, WorkspaceTabGroup};
use crate::component::ComponentAction;
use crate::interaction::{UiAction, UiActionResult};

impl ComponentAction for WorkspaceTabBar {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        let before = self.state.interaction(self.options.tabs.len());
        if action.target() != &self.state.state_id {
            return UiActionResult::ignored(self.state.state_id.clone(), before);
        }
        let events = self.apply_ui_action(action);
        if events.is_empty() {
            return UiActionResult::ignored(self.state.state_id.clone(), before);
        }
        UiActionResult::handled(
            self.state.state_id.clone(),
            action,
            before,
            self.state.interaction(self.options.tabs.len()),
        )
    }
}

impl WorkspaceTabBar {
    fn apply_ui_action(&mut self, action: &UiAction) -> Vec<WorkspaceTabBarEvent> {
        match action {
            UiAction::SetSelectedIndex { selected_index, .. } => {
                self.select_tab_by_visual_index(*selected_index)
            }
            UiAction::TabSelect { tab_id, .. } => {
                self.apply_action(WorkspaceTabBarAction::SelectTab {
                    tab_id: WorkspaceTabId::new(tab_id),
                })
            }
            UiAction::TabAdd {
                tab_id,
                label,
                activate,
                ..
            } => self.apply_action(WorkspaceTabBarAction::AddTab {
                tab: WorkspaceTab::new(tab_id.as_str(), label.as_str()),
                activate: *activate,
            }),
            UiAction::TabClose { .. }
            | UiAction::TabCloseOthers { .. }
            | UiAction::TabCloseToRight { .. }
            | UiAction::TabCloseToLeft { .. }
            | UiAction::TabCloseAll { .. }
            | UiAction::TabRestoreClosed { .. } => self.apply_close_action(action),
            UiAction::TabPin { tab_id, pinned, .. } => self.apply_pin(tab_id, *pinned),
            UiAction::TabMove { .. }
            | UiAction::TabMoveToGroup { .. }
            | UiAction::TabMoveToNewGroup { .. } => self.apply_tab_move(action),
            UiAction::TabMoveGroup { .. }
            | UiAction::TabRenameGroup { .. }
            | UiAction::TabSetGroupColor { .. }
            | UiAction::TabUngroup { .. }
            | UiAction::TabCloseGroup { .. }
            | UiAction::TabToggleGroupCollapse { .. } => self.apply_group_mutation(action),
            _ => Vec::new(),
        }
    }

    fn apply_close_action(&mut self, action: &UiAction) -> Vec<WorkspaceTabBarEvent> {
        let close = match action {
            UiAction::TabClose { tab_id, .. } => WorkspaceTabBarAction::CloseTab {
                tab_id: WorkspaceTabId::new(tab_id),
            },
            UiAction::TabCloseOthers { tab_id, .. } => WorkspaceTabBarAction::CloseOthers {
                tab_id: WorkspaceTabId::new(tab_id),
            },
            UiAction::TabCloseToRight { tab_id, .. } => WorkspaceTabBarAction::CloseToRight {
                tab_id: WorkspaceTabId::new(tab_id),
            },
            UiAction::TabCloseToLeft { tab_id, .. } => WorkspaceTabBarAction::CloseToLeft {
                tab_id: WorkspaceTabId::new(tab_id),
            },
            UiAction::TabCloseAll { .. } => WorkspaceTabBarAction::CloseAll,
            UiAction::TabRestoreClosed { .. } => WorkspaceTabBarAction::RestoreClosedTab,
            _ => return Vec::new(),
        };
        self.apply_action(close)
    }

    fn apply_tab_move(&mut self, action: &UiAction) -> Vec<WorkspaceTabBarEvent> {
        let move_action = match action {
            UiAction::TabMove {
                tab_id,
                to_visual_index,
                ..
            } => WorkspaceTabBarAction::MoveTab {
                tab_id: WorkspaceTabId::new(tab_id),
                to_visual_index: *to_visual_index,
            },
            UiAction::TabMoveToGroup {
                tab_id, group_id, ..
            } => WorkspaceTabBarAction::MoveToGroup {
                tab_id: WorkspaceTabId::new(tab_id),
                target: group_target(group_id),
            },
            UiAction::TabMoveToNewGroup {
                tab_id,
                group_id,
                group_label,
                ..
            } => WorkspaceTabBarAction::MoveToGroup {
                tab_id: WorkspaceTabId::new(tab_id),
                target: WorkspaceTabGroupTarget::NewGroup(WorkspaceTabGroup::new(
                    group_id.as_str(),
                    group_label.as_str(),
                )),
            },
            _ => return Vec::new(),
        };
        self.apply_action(move_action)
    }

    fn apply_group_mutation(&mut self, action: &UiAction) -> Vec<WorkspaceTabBarEvent> {
        let group_action = match action {
            UiAction::TabMoveGroup {
                group_id, to_index, ..
            } => WorkspaceTabBarAction::MoveGroup {
                group_id: WorkspaceTabGroupId::new(group_id),
                to_index: *to_index,
            },
            UiAction::TabRenameGroup {
                group_id, label, ..
            } => WorkspaceTabBarAction::RenameGroup {
                group_id: WorkspaceTabGroupId::new(group_id),
                label: label.clone(),
            },
            UiAction::TabSetGroupColor {
                group_id, color, ..
            } => WorkspaceTabBarAction::SetGroupColor {
                group_id: WorkspaceTabGroupId::new(group_id),
                color: color.clone(),
            },
            UiAction::TabUngroup { group_id, .. } => WorkspaceTabBarAction::Ungroup {
                group_id: WorkspaceTabGroupId::new(group_id),
            },
            UiAction::TabCloseGroup { group_id, .. } => WorkspaceTabBarAction::CloseGroup {
                group_id: WorkspaceTabGroupId::new(group_id),
            },
            UiAction::TabToggleGroupCollapse { group_id, .. } => {
                WorkspaceTabBarAction::ToggleGroupCollapse {
                    group_id: WorkspaceTabGroupId::new(group_id),
                }
            }
            _ => return Vec::new(),
        };
        self.apply_action(group_action)
    }

    fn select_tab_by_visual_index(&mut self, index: usize) -> Vec<WorkspaceTabBarEvent> {
        let Some(tab_id) = self.visual_tabs().get(index).map(|tab| tab.id.clone()) else {
            return Vec::new();
        };
        self.apply_action(WorkspaceTabBarAction::SelectTab { tab_id })
    }

    fn apply_pin(&mut self, tab_id: &str, pinned: bool) -> Vec<WorkspaceTabBarEvent> {
        let tab_id = WorkspaceTabId::new(tab_id);
        let action = if pinned {
            WorkspaceTabBarAction::PinTab { tab_id }
        } else {
            WorkspaceTabBarAction::UnpinTab { tab_id }
        };
        self.apply_action(action)
    }
}

#[cfg(test)]
#[path = "component_action_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "component_action_private_tests.rs"]
mod private_dispatch_tests;

fn group_target(group_id: &Option<String>) -> WorkspaceTabGroupTarget {
    group_id
        .as_ref()
        .map_or(WorkspaceTabGroupTarget::Ungrouped, |value| {
            WorkspaceTabGroupTarget::Existing(WorkspaceTabGroupId::new(value))
        })
}
