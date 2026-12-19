use super::*;

#[test]
fn add_tab_is_typed_action_and_can_activate_new_tab() {
    let mut bar = WorkspaceTabBar::new("Workspace").tab(WorkspaceTab::new("main", "Main"));

    let events = bar.apply_action(WorkspaceTabBarAction::AddTab {
        tab: WorkspaceTab::new("scratch", "Scratch"),
        activate: true,
    });

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabAdded {
            tab_id: WorkspaceTabId::new("scratch")
        }],
        events
    );
    assert_eq!(2, bar.options().tabs.len());
    assert_eq!(
        Some(&WorkspaceTabId::new("scratch")),
        bar.state().active_tab_id.as_ref()
    );
    assert_eq!("closeable_tab_added", bar.event_log()[0].name());
}

#[test]
fn closed_tab_history_restores_last_closed_tab_through_typed_action() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"))
        .active_tab_id("one");

    let closed = bar.apply_action(WorkspaceTabBarAction::CloseTab {
        tab_id: WorkspaceTabId::new("two"),
    });
    let restored = bar.apply_action(WorkspaceTabBarAction::RestoreClosedTab);
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabClosed {
            tab_id: WorkspaceTabId::new("two")
        }],
        closed
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabRestored {
            tab_id: WorkspaceTabId::new("two")
        }],
        restored
    );
    assert_eq!(vec!["one", "two"], visual_ids);
    assert_eq!(
        Some(&WorkspaceTabId::new("two")),
        bar.state().active_tab_id.as_ref()
    );
    assert!(bar.state().recently_closed_tabs.is_empty());
}

#[test]
fn move_tab_rejects_crossing_the_pinned_region() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let events = bar.apply_action(WorkspaceTabBarAction::MoveTab {
        tab_id: WorkspaceTabId::new("loose"),
        to_visual_index: 0,
    });
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert!(events.is_empty());
    assert_eq!(vec!["pinned", "loose"], visual_ids);
}

#[test]
fn move_group_reorders_declared_groups_and_visual_tabs() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .group(WorkspaceTabGroup::new("notes", "Notes"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"))
        .tab(WorkspaceTab::new("notes-a", "Notes A").group_id("notes"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let events = bar.apply_action(WorkspaceTabBarAction::MoveGroup {
        group_id: "docs".into(),
        to_index: 1,
    });
    let group_ids: Vec<&str> = bar
        .options()
        .groups
        .iter()
        .map(|group| group.id.as_str())
        .collect();
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["notes", "docs"], group_ids);
    assert_eq!(vec!["pinned", "notes-a", "docs-a", "loose"], visual_ids);
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupReordered {
            group_id: "docs".into(),
            from: 0,
            to: 1
        }],
        events
    );
    assert_eq!("closeable_tab_group_reordered", events[0].name());
}

#[test]
fn move_to_group_rejects_pinned_and_ungroupable_tabs() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("virtual", "Virtual").groupable(false));

    let pinned_events = bar.apply_action(WorkspaceTabBarAction::MoveToGroup {
        tab_id: WorkspaceTabId::new("pinned"),
        target: WorkspaceTabGroupTarget::Existing("docs".into()),
    });
    let ungroupable_events = bar.apply_action(WorkspaceTabBarAction::MoveToGroup {
        tab_id: WorkspaceTabId::new("virtual"),
        target: WorkspaceTabGroupTarget::NewGroup(WorkspaceTabGroup::new("created", "Created")),
    });

    assert!(pinned_events.is_empty());
    assert!(ungroupable_events.is_empty());
    assert_eq!(None, bar.options().tabs[0].group_id);
    assert_eq!(None, bar.options().tabs[1].group_id);
    assert!(
        bar.options()
            .groups
            .iter()
            .all(|group| group.id != WorkspaceTabGroupId::new("created"))
    );
}
