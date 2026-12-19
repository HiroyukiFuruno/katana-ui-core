use super::super::{
    CLOSEABLE_TAB_DRAG_TAG, WorkspaceGroupContextCommand, WorkspaceTab, WorkspaceTabBar,
    WorkspaceTabBarAction, WorkspaceTabBarOptions, WorkspaceTabBarState, WorkspaceTabChildState,
    WorkspaceTabContextCommand, WorkspaceTabContextMenu, WorkspaceTabDropPosition,
    WorkspaceTabGroup, WorkspaceTabGroupId, WorkspaceTabGroupTarget, WorkspaceTabId,
    WorkspaceTabOverflowPlan, WorkspaceTabTone,
};

use crate::molecule::selection::{
    ContextMenuAction, ContextMenuAnchor, ContextMenuEvent, ContextMenuItem, ContextMenuItemKind,
};

use crate::render_model::{UiIconProps, UiStateId, UiSvgPaintPolicy};

use crate::render_model::{UiNode, UiNodeKind};

#[test]
fn tab_context_menu_accepts_consumer_provided_items() {
    let anchor = ContextMenuAnchor::NodeId("tab-editor".to_string());
    let menu = WorkspaceTabContextMenu::menu(
        "Custom tab menu",
        anchor.clone(),
        vec![ContextMenuItem::action("split-right", "Split Right")],
    );
    let node = UiNode::from(menu);

    assert_eq!(UiNodeKind::ContextMenu, node.kind());
    assert_eq!(anchor, node.props().context_menu.anchor);
    assert_eq!("split-right", node.props().context_menu.items[0].id);
    assert_eq!("Split Right", node.props().context_menu.items[0].label);
}

#[test]
fn state_and_overflow_models_are_typed_and_addressable() {
    let tab = WorkspaceTab::new("draft", "Draft");
    let state = WorkspaceTabBarState::new(std::slice::from_ref(&tab));
    let plan = WorkspaceTabOverflowPlan {
        visible_tab_ids: vec![WorkspaceTabId::new("draft")],
        hidden_tab_ids: Vec::new(),
        overflow_visible: false,
    };
    let child = WorkspaceTabChildState {
        tab_id: WorkspaceTabId::new("draft"),
        state_id: UiStateId::new("child"),
    };

    assert_eq!(Some(&tab.id), plan.visible_tab_ids.first());
    assert!(state.child_state_id(&tab.id).is_some());
    assert_eq!("draft", child.tab_id.as_str());
}

#[test]
fn less_common_actions_and_options_remain_part_of_the_contract() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"));
    let default_options = WorkspaceTabBarOptions::default();
    let all_drop_positions = [
        WorkspaceTabDropPosition::Before,
        WorkspaceTabDropPosition::After,
        WorkspaceTabDropPosition::InsideGroup,
        WorkspaceTabDropPosition::NewGroup,
    ];

    bar.apply_action(WorkspaceTabBarAction::SelectTab {
        tab_id: WorkspaceTabId::new("one"),
    });
    bar.apply_action(WorkspaceTabBarAction::PinTab {
        tab_id: WorkspaceTabId::new("two"),
    });
    bar.apply_action(WorkspaceTabBarAction::UnpinTab {
        tab_id: WorkspaceTabId::new("two"),
    });
    bar.apply_action(WorkspaceTabBarAction::MoveToGroup {
        tab_id: WorkspaceTabId::new("one"),
        target: WorkspaceTabGroupTarget::Ungrouped,
    });
    bar.apply_action(WorkspaceTabBarAction::AddTab {
        tab: WorkspaceTab::new("three", "Three"),
        activate: true,
    });

    assert_eq!(44, default_options.overflow_trigger_width);
    assert_eq!(4, all_drop_positions.len());
    assert_eq!(3, bar.options().tabs.len());
    assert_eq!(
        Some(&WorkspaceTabId::new("three")),
        bar.state().active_tab_id.as_ref()
    );
    assert!(!bar.event_log().is_empty());
}

#[path = "api_contract/tab_group_workspace.rs"]
mod tab_group_workspace;

#[path = "api_contract/context_menu_actions.rs"]
mod context_menu_actions;

#[path = "api_contract/actions_commands_context.rs"]
mod actions_commands_context;
