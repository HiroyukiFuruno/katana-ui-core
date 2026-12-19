use super::*;

#[test]
fn move_tab_emits_reordered_event_and_updates_visual_order() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"))
        .tab(WorkspaceTab::new("three", "Three"));

    let events = bar.apply_action(WorkspaceTabBarAction::MoveTab {
        tab_id: WorkspaceTabId::new("one"),
        to_visual_index: 2,
    });
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["two", "three", "one"], visual_ids);
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabReordered {
            tab_id: WorkspaceTabId::new("one"),
            from: 0,
            to: 2
        }],
        events
    );
}

#[test]
fn nested_group_ordering_exposes_parent_child_structure_in_visual_traversal() {
    let bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("team", "Team"))
        .group(WorkspaceTabGroup::new("team/active", "Active").parent_group("team"))
        .group(WorkspaceTabGroup::new("team/archive", "Archive").parent_group("team"))
        .group(WorkspaceTabGroup::new("notes", "Notes"))
        .tab(WorkspaceTab::new("loose", "Loose"))
        .tab(WorkspaceTab::new("team-note", "Team Note").group_id("team"))
        .tab(WorkspaceTab::new("active-a", "Active A").group_id("team/active"))
        .tab(WorkspaceTab::new("archive-a", "Archive A").group_id("team/archive"))
        .tab(WorkspaceTab::new("notes-a", "Notes A").group_id("notes"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true));

    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![
            "pinned",
            "team-note",
            "active-a",
            "archive-a",
            "notes-a",
            "loose"
        ],
        visual_ids
    );
}

#[test]
fn nested_group_collapse_controls_descendant_visibility_in_visual_state() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("team", "Team"))
        .group(WorkspaceTabGroup::new("team/active", "Active").parent_group("team"))
        .tab(WorkspaceTab::new("team-note", "Team Note").group_id("team"))
        .tab(WorkspaceTab::new("active-a", "Active A").group_id("team/active"))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let collapsed = bar.apply_action(WorkspaceTabBarAction::ToggleGroupCollapse {
        group_id: "team".into(),
    });
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupCollapseChanged {
            group_id: "team".into(),
            collapsed: true
        }],
        collapsed
    );
    assert_eq!(vec!["loose"], visual_ids);
}

#[test]
fn empty_leaf_groups_do_not_emit_empty_group_headers() {
    let bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("ghost", "Ghost"))
        .group(WorkspaceTabGroup::new("team", "Team"))
        .group(WorkspaceTabGroup::new("team/archive", "Archive").parent_group("team"))
        .tab(WorkspaceTab::new("archive-tab", "Archive Tab").group_id("team/archive"))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let node = UiNode::from(bar);
    let child_labels: Vec<&str> = node
        .children()
        .iter()
        .map(|child| child.props().label.as_str())
        .collect();

    assert_eq!(
        vec!["Team", "Archive", "Archive Tab", "Loose"],
        child_labels
    );
}

#[test]
fn empty_group_tabs_do_not_affect_visual_tab_order() {
    let bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("ghost", "Ghost"))
        .group(WorkspaceTabGroup::new("team", "Team").collapsed(true))
        .group(WorkspaceTabGroup::new("team/active", "Active").parent_group("team"))
        .tab(WorkspaceTab::new("active-tab", "Active Tab").group_id("team/active"))
        .tab(WorkspaceTab::new("loose", "Loose"));

    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["loose"], visual_ids);
}

#[test]
fn child_state_ids_are_unique_and_separate_from_parent_state() {
    let bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("one", "One"))
        .tab(WorkspaceTab::new("two", "Two"));
    let child_ids: HashSet<&str> = bar
        .state()
        .child_states
        .iter()
        .map(|child| child.state_id.as_str())
        .collect();

    assert_eq!(2, child_ids.len());
    assert!(
        bar.state()
            .child_states
            .iter()
            .all(|child| child.state_id != bar.state().state_id)
    );
}
