use super::actions::WorkspaceTabGroupTarget;

use super::bar::WorkspaceTabBar;

use super::events::WorkspaceTabBarEvent;

use super::identifiers::{WorkspaceTabGroupId, WorkspaceTabId};

#[path = "group_mutations/group.rs"]
mod group;

#[path = "group_mutations/group_move.rs"]
mod group_move;
