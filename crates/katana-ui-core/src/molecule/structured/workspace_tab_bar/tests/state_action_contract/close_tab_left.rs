use super::*;

#[test]
fn dirty_close_requires_confirm_before_tab_closed() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("draft", "Draft").dirty(true))
        .active_tab_id("draft");

    let request = bar.apply_action(WorkspaceTabBarAction::CloseTab {
        tab_id: WorkspaceTabId::new("draft"),
    });
    let confirm = bar.apply_action(WorkspaceTabBarAction::ConfirmClose {
        tab_id: WorkspaceTabId::new("draft"),
    });

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabCloseRequested {
            tab_id: WorkspaceTabId::new("draft")
        }],
        request
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabClosed {
            tab_id: WorkspaceTabId::new("draft")
        }],
        confirm
    );
    let event_names: Vec<&str> = bar
        .event_log()
        .iter()
        .map(WorkspaceTabBarEvent::name)
        .collect();
    assert_eq!(
        vec!["closeable_tab_close_requested", "closeable_tab_closed"],
        event_names
    );
    assert!(bar.options().tabs.is_empty());
}

#[test]
fn close_to_left_right_and_all_follow_visual_tab_order() {
    let mut right_bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"))
        .tab(WorkspaceTab::new("three", "Three"));
    let right_events = right_bar.apply_action(WorkspaceTabBarAction::CloseToRight {
        tab_id: WorkspaceTabId::new("one"),
    });
    let right_remaining: Vec<&str> = right_bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    let mut left_bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"))
        .tab(WorkspaceTab::new("three", "Three"));
    let left_events = left_bar.apply_action(WorkspaceTabBarAction::CloseToLeft {
        tab_id: WorkspaceTabId::new("three"),
    });
    let left_remaining: Vec<&str> = left_bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    let mut all_bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("scratch", "Scratch"));
    let all_events = all_bar.apply_action(WorkspaceTabBarAction::CloseAll);
    let all_remaining: Vec<&str> = all_bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["one"], right_remaining);
    assert_eq!(2, right_events.len());
    assert_eq!(
        Some(&WorkspaceTabId::new("one")),
        right_bar.state().active_tab_id.as_ref()
    );
    assert_eq!(vec!["three"], left_remaining);
    assert_eq!(2, left_events.len());
    assert_eq!(
        Some(&WorkspaceTabId::new("three")),
        left_bar.state().active_tab_id.as_ref()
    );
    assert_eq!(vec!["pinned"], all_remaining);
    assert_eq!(1, all_events.len());
}

#[test]
fn close_to_left_right_endpoint_targets_are_noop() {
    let mut right_bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"));
    let right_events = right_bar.apply_action(WorkspaceTabBarAction::CloseToRight {
        tab_id: WorkspaceTabId::new("two"),
    });

    let mut left_bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"));
    let left_events = left_bar.apply_action(WorkspaceTabBarAction::CloseToLeft {
        tab_id: WorkspaceTabId::new("one"),
    });

    assert!(right_events.is_empty());
    assert!(left_events.is_empty());
    assert_eq!(2, right_bar.options().tabs.len());
    assert_eq!(2, left_bar.options().tabs.len());
}

#[test]
fn missing_bulk_close_targets_and_idle_keyboard_cancel_are_noops() {
    let missing = WorkspaceTabId::new("missing");
    for action in [
        WorkspaceTabBarAction::CloseOthers {
            tab_id: missing.clone(),
        },
        WorkspaceTabBarAction::CloseToRight {
            tab_id: missing.clone(),
        },
        WorkspaceTabBarAction::CloseToLeft {
            tab_id: missing.clone(),
        },
    ] {
        let mut bar = WorkspaceTabBar::new("Workspace").tab(WorkspaceTab::new("one", "One"));
        assert!(bar.apply_action(action).is_empty());
    }

    let mut bar = WorkspaceTabBar::new("Workspace").tab(WorkspaceTab::new("one", "One"));
    assert!(
        bar.apply_keyboard_input(WorkspaceTabKeyboardInput::CancelDrag, &[])
            .is_empty()
    );
}

#[test]
fn close_missing_group_is_a_noop() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"));

    assert!(
        bar.apply_action(WorkspaceTabBarAction::CloseGroup {
            group_id: "missing".into(),
        })
        .is_empty()
    );
    assert_eq!(1, bar.options().groups.len());
    assert_eq!(1, bar.options().tabs.len());
}
