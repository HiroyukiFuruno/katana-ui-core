use super::*;

#[test]
fn move_to_group_supports_existing_and_new_group_targets() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("article", "Article"))
        .tab(WorkspaceTab::new("scratch", "Scratch"));

    let existing = bar.apply_action(WorkspaceTabBarAction::MoveToGroup {
        tab_id: WorkspaceTabId::new("article"),
        target: WorkspaceTabGroupTarget::Existing("docs".into()),
    });
    let created = bar.apply_action(WorkspaceTabBarAction::MoveToGroup {
        tab_id: WorkspaceTabId::new("scratch"),
        target: WorkspaceTabGroupTarget::NewGroup(WorkspaceTabGroup::new("notes", "Notes")),
    });

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabGroupChanged {
            tab_id: WorkspaceTabId::new("article"),
            group_id: Some("docs".into())
        }],
        existing
    );
    assert_eq!(
        vec![
            WorkspaceTabBarEvent::GroupCreated {
                group_id: "notes".into()
            },
            WorkspaceTabBarEvent::TabGroupChanged {
                tab_id: WorkspaceTabId::new("scratch"),
                group_id: Some("notes".into())
            }
        ],
        created
    );
    assert_eq!(
        Some(&"docs".into()),
        bar.options().tabs[0].group_id.as_ref()
    );
    assert_eq!(
        Some(&"notes".into()),
        bar.options().tabs[1].group_id.as_ref()
    );
    assert_eq!(2, bar.options().groups.len());
}

#[test]
fn move_group_clamps_out_of_range_target_index_to_last_declared_group() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .group(WorkspaceTabGroup::new("notes", "Notes"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"))
        .tab(WorkspaceTab::new("notes-a", "Notes A").group_id("notes"));

    let events = bar.apply_action(WorkspaceTabBarAction::MoveGroup {
        group_id: "docs".into(),
        to_index: 99,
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
    assert_eq!(vec!["notes-a", "docs-a"], visual_ids);
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupReordered {
            group_id: "docs".into(),
            from: 0,
            to: 1
        }],
        events
    );
}

#[test]
fn select_tab_and_collapse_child_group_work_at_nested_depth() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("team", "Team"))
        .group(WorkspaceTabGroup::new("team/active", "Active").parent_group("team"))
        .group(WorkspaceTabGroup::new("team/active/archive", "Archive").parent_group("team/active"))
        .tab(WorkspaceTab::new("team-note", "Team Note").group_id("team"))
        .tab(WorkspaceTab::new("active-a", "Active A").group_id("team/active"))
        .tab(WorkspaceTab::new("archive-a", "Archive A").group_id("team/active/archive"))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();
    assert_eq!(
        vec!["team-note", "active-a", "archive-a", "loose"],
        visual_ids
    );

    let selected = bar.apply_action(WorkspaceTabBarAction::SelectTab {
        tab_id: WorkspaceTabId::new("archive-a"),
    });
    let collapsed_child = bar.apply_action(WorkspaceTabBarAction::ToggleGroupCollapse {
        group_id: "team/active".into(),
    });
    let collapsed_root = bar.apply_action(WorkspaceTabBarAction::ToggleGroupCollapse {
        group_id: "team".into(),
    });
    let collapsed_grandchild = bar.apply_action(WorkspaceTabBarAction::ToggleGroupCollapse {
        group_id: "team/active/archive".into(),
    });
    let visible_after_nested_collapses: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabSelected {
            tab_id: WorkspaceTabId::new("archive-a")
        }],
        selected
    );
    assert_eq!(
        Some(&WorkspaceTabId::new("archive-a")),
        bar.state().active_tab_id.as_ref()
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: WorkspaceTabGroupId::new("team/active"),
            collapsed: true
        }],
        collapsed_child
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: WorkspaceTabGroupId::new("team"),
            collapsed: true
        }],
        collapsed_root
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: WorkspaceTabGroupId::new("team/active/archive"),
            collapsed: true
        }],
        collapsed_grandchild
    );
    assert_eq!(vec!["loose"], visible_after_nested_collapses);
}
