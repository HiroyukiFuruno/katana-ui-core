use super::super::{
    WorkspaceTab, WorkspaceTabBar, WorkspaceTabBarAction, WorkspaceTabBarEvent,
    WorkspaceTabGroupId, WorkspaceTabId, WorkspaceTabKey, WorkspaceTabKeyboardController,
    WorkspaceTabKeyboardInput, WorkspaceTabKeyboardShortcut,
};

#[test]
fn event_names_cover_every_workspace_tab_event() {
    let tab_id = WorkspaceTabId::new("tab");
    let group_id = WorkspaceTabGroupId::new("group");
    let events = [
        WorkspaceTabBarEvent::TabAdded {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::TabSelected {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::TabCloseRequested {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::TabClosed {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::TabRestored {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::TabReordered {
            tab_id: tab_id.clone(),
            from: 0,
            to: 1,
        },
        WorkspaceTabBarEvent::TabPinChanged {
            tab_id: tab_id.clone(),
            pinned: true,
        },
        WorkspaceTabBarEvent::TabGroupChanged {
            tab_id: tab_id.clone(),
            group_id: Some(group_id.clone()),
        },
        WorkspaceTabBarEvent::GroupCreated {
            group_id: group_id.clone(),
        },
        WorkspaceTabBarEvent::GroupReordered {
            group_id: group_id.clone(),
            from: 0,
            to: 1,
        },
        WorkspaceTabBarEvent::GroupRenamed {
            group_id: group_id.clone(),
            label: "Group".to_owned(),
        },
        WorkspaceTabBarEvent::GroupColorChanged {
            group_id: group_id.clone(),
            color: "#fff".to_owned(),
        },
        WorkspaceTabBarEvent::GroupRemoved {
            group_id: group_id.clone(),
        },
        WorkspaceTabBarEvent::DragStarted {
            tab_id: tab_id.clone(),
        },
        WorkspaceTabBarEvent::DragEnded {
            tab_id: tab_id.clone(),
            committed: true,
        },
        WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: group_id.clone(),
            collapsed: true,
        },
        WorkspaceTabBarEvent::OverflowOpened {
            hidden_tab_ids: vec![tab_id],
        },
    ];

    assert_eq!(
        [
            "closeable_tab_added",
            "closeable_tab_selected",
            "closeable_tab_close_requested",
            "closeable_tab_closed",
            "closeable_tab_restored",
            "closeable_tab_reordered",
            "closeable_tab_pin_changed",
            "closeable_tab_group_changed",
            "closeable_tab_group_created",
            "closeable_tab_group_reordered",
            "closeable_tab_group_renamed",
            "closeable_tab_group_color_changed",
            "closeable_tab_group_removed",
            "closeable_tab_drag_started",
            "closeable_tab_drag_ended",
            "closeable_tab_group_collapse_changed",
            "closeable_tab_overflow_opened",
        ],
        events.map(|event| event.name())
    );
}

#[path = "keyboard_contract/boundaries_keyboard.rs"]
mod boundaries_keyboard;

#[path = "keyboard_contract/tab_keyboard_visible.rs"]
mod tab_keyboard_visible;
use tab_keyboard_visible::visible_tabs;
