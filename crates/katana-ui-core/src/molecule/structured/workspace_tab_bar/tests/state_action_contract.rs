use super::super::{
    CLOSEABLE_TAB_DRAG_TAG, WorkspaceTab, WorkspaceTabBar, WorkspaceTabBarAction,
    WorkspaceTabBarEvent, WorkspaceTabDropRules, WorkspaceTabGroup, WorkspaceTabGroupId,
    WorkspaceTabGroupTarget, WorkspaceTabId, WorkspaceTabKeyboardInput,
};

use crate::interaction::drag_and_drop::{DropEffect, DropIndicatorOrientation};

use crate::render_model::{UiNode, UiNodeKind};

use std::collections::HashSet;

#[test]
fn add_activation_close_record_and_duplicate_restore_history_are_explicit() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .recently_closed_tab(WorkspaceTab::new("one", "Older duplicate"));

    let added = bar.apply_action(WorkspaceTabBarAction::AddTab {
        tab: WorkspaceTab::new("two", "Two"),
        activate: true,
    });
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabAdded {
            tab_id: WorkspaceTabId::new("two")
        }],
        added
    );
    assert_eq!(
        Some(&WorkspaceTabId::new("two")),
        bar.state().active_tab_id.as_ref()
    );

    assert!(
        bar.apply_action(WorkspaceTabBarAction::RestoreClosedTab)
            .is_empty()
    );

    let closed = bar.apply_action(WorkspaceTabBarAction::CloseTab {
        tab_id: WorkspaceTabId::new("two"),
    });
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabClosed {
            tab_id: WorkspaceTabId::new("two")
        }],
        closed
    );
    assert_eq!(1, bar.state().recently_closed_tabs.len());
}

#[path = "state_action_contract/collapsed_group_auto_expands.rs"]
mod collapsed_group_auto_expands;

#[path = "state_action_contract/tab_move_action.rs"]
mod tab_move_action;

#[path = "state_action_contract/visual_group_order.rs"]
mod visual_group_order;

#[path = "state_action_contract/close_boundaries_cover.rs"]
mod close_boundaries_cover;

#[path = "state_action_contract/tabs_before_pinned.rs"]
mod tabs_before_pinned;

#[path = "state_action_contract/group_typed_close.rs"]
mod group_typed_close;

#[path = "state_action_contract/close_tab_left.rs"]
mod close_tab_left;

#[path = "state_action_contract/group_move.rs"]
mod group_move;

#[path = "state_action_contract/pinned_drop_grouped.rs"]
mod pinned_drop_grouped;
