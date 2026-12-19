use super::actions::{WorkspaceTabBarAction, WorkspaceTabGroupTarget};

use super::identifiers::{WorkspaceTabGroupId, WorkspaceTabId};

use super::options::WorkspaceTabGroup;

use crate::molecule::selection::ContextMenuItem;

use serde::{Deserialize, Serialize};

const MOVE_TO_GROUP_ITEM_PREFIX: &str = "move-to-group:";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceTabContextCommand {
    Close,
    CloseOthers,
    CloseAll,
    CloseToRight,
    CloseToLeft,
    RestoreClosed,
    Pin,
    Unpin,
    MoveToNewGroup,
    MoveToGroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceGroupContextCommand {
    Rename,
    SetColor,
    Collapse,
    Expand,
    Move,
    Ungroup,
    Close,
}

impl WorkspaceGroupContextCommand {
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::SetColor => "set-color",
            Self::Collapse => "collapse",
            Self::Expand => "expand",
            Self::Move => "move",
            Self::Ungroup => "ungroup",
            Self::Close => "close-group",
        }
    }

    #[must_use]
    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "rename" => Some(Self::Rename),
            "set-color" => Some(Self::SetColor),
            "collapse" => Some(Self::Collapse),
            "expand" => Some(Self::Expand),
            "move" => Some(Self::Move),
            "ungroup" => Some(Self::Ungroup),
            "close-group" => Some(Self::Close),
            _ => None,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rename => "Rename Group",
            Self::SetColor => "Set Group Color",
            Self::Collapse => "Collapse Group",
            Self::Expand => "Expand Group",
            Self::Move => "Move Group",
            Self::Ungroup => "Ungroup",
            Self::Close => "Close Group",
        }
    }

    #[must_use]
    pub fn to_context_menu_item(self) -> ContextMenuItem {
        ContextMenuItem::action(self.id(), self.label())
    }

    #[must_use]
    pub fn to_group_action(self, group: &WorkspaceTabGroup) -> Option<WorkspaceTabBarAction> {
        match self {
            Self::Collapse if !group.collapsed => {
                Some(WorkspaceTabBarAction::ToggleGroupCollapse {
                    group_id: group.id.clone(),
                })
            }
            Self::Expand if group.collapsed => Some(WorkspaceTabBarAction::ToggleGroupCollapse {
                group_id: group.id.clone(),
            }),
            Self::Ungroup => Some(WorkspaceTabBarAction::Ungroup {
                group_id: group.id.clone(),
            }),
            Self::Close => Some(WorkspaceTabBarAction::CloseGroup {
                group_id: group.id.clone(),
            }),
            _ => None,
        }
    }

    #[must_use]
    pub fn move_group_action(
        group_id: WorkspaceTabGroupId,
        to_index: usize,
    ) -> WorkspaceTabBarAction {
        WorkspaceTabBarAction::MoveGroup { group_id, to_index }
    }

    #[must_use]
    pub fn rename_group_action(
        group_id: WorkspaceTabGroupId,
        label: impl Into<String>,
    ) -> WorkspaceTabBarAction {
        WorkspaceTabBarAction::RenameGroup {
            group_id,
            label: label.into(),
        }
    }

    #[must_use]
    pub fn set_group_color_action(
        group_id: WorkspaceTabGroupId,
        color: impl Into<String>,
    ) -> WorkspaceTabBarAction {
        WorkspaceTabBarAction::SetGroupColor {
            group_id,
            color: color.into(),
        }
    }
}

#[path = "context_commands/workspace_tab_context_command.rs"]
mod workspace_tab_context_command;
