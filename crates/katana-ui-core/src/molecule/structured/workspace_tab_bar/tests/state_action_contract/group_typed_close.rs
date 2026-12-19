use super::*;

#[test]
fn bulk_close_keeps_pinned_and_non_closeable_tabs() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("fixed", "Fixed").closeable(false))
        .tab(WorkspaceTab::new("active", "Active"))
        .tab(WorkspaceTab::new("right", "Right"))
        .active_tab_id("active");

    let events = bar.apply_action(WorkspaceTabBarAction::CloseAll);
    let remaining_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["pinned", "fixed"], remaining_ids);
    assert_eq!(2, events.len());
    assert_eq!(
        Some(&WorkspaceTabId::new("pinned")),
        bar.state().active_tab_id.as_ref()
    );
}

#[test]
fn rename_group_updates_label_and_emits_typed_event() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"));

    let events = bar.apply_action(WorkspaceTabBarAction::RenameGroup {
        group_id: "docs".into(),
        label: "Reference".to_string(),
    });
    let node = UiNode::from(bar.clone());

    assert_eq!("Reference", bar.options().groups[0].label);
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupRenamed {
            group_id: "docs".into(),
            label: "Reference".to_string()
        }],
        events
    );
    assert_eq!("closeable_tab_group_renamed", events[0].name());
    assert!(
        node.children()
            .iter()
            .any(|child| child.props().label == "Reference")
    );
}

#[test]
fn group_color_ungroup_and_close_group_emit_typed_events() {
    let mut color_bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs").color("#4a90d9"));
    let color_events = color_bar.apply_action(WorkspaceTabBarAction::SetGroupColor {
        group_id: "docs".into(),
        color: "#5aa65a".to_string(),
    });

    assert_eq!("#5aa65a", color_bar.options().groups[0].color);
    assert_eq!(
        vec![WorkspaceTabBarEvent::GroupColorChanged {
            group_id: "docs".into(),
            color: "#5aa65a".to_string()
        }],
        color_events
    );

    let mut ungroup_bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"))
        .tab(WorkspaceTab::new("docs-b", "Docs B").group_id("docs"));
    let ungroup_events = ungroup_bar.apply_action(WorkspaceTabBarAction::Ungroup {
        group_id: "docs".into(),
    });

    assert!(ungroup_bar.options().groups.is_empty());
    assert!(
        ungroup_bar
            .options()
            .tabs
            .iter()
            .all(|tab| tab.group_id.is_none())
    );
    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabGroupChanged {
                tab_id: WorkspaceTabId::new("docs-a"),
                group_id: None
            },
            WorkspaceTabBarEvent::TabGroupChanged {
                tab_id: WorkspaceTabId::new("docs-b"),
                group_id: None
            },
            WorkspaceTabBarEvent::GroupRemoved {
                group_id: "docs".into()
            }
        ],
        ungroup_events
    );

    let mut close_bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"))
        .tab(WorkspaceTab::new("docs-b", "Docs B").group_id("docs"))
        .tab(WorkspaceTab::new("loose", "Loose"));
    let close_events = close_bar.apply_action(WorkspaceTabBarAction::CloseGroup {
        group_id: "docs".into(),
    });
    let remaining_ids: Vec<&str> = close_bar
        .options()
        .tabs
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["loose"], remaining_ids);
    assert!(close_bar.options().groups.is_empty());
    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("docs-a")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("docs-b")
            },
            WorkspaceTabBarEvent::GroupRemoved {
                group_id: "docs".into()
            }
        ],
        close_events
    );
}

#[test]
fn group_collapse_and_overflow_emit_typed_events() {
    let mut bar = WorkspaceTabBar::new("Workspace").group(WorkspaceTabGroup::new("docs", "Docs"));

    let collapse = bar.apply_action(WorkspaceTabBarAction::ToggleGroupCollapse {
        group_id: "docs".into(),
    });
    let overflow = bar.apply_action(WorkspaceTabBarAction::OpenOverflow {
        hidden_tab_ids: vec![WorkspaceTabId::new("hidden")],
    });

    assert_eq!("closeable_tab_group_collapse_changed", collapse[0].name());
    assert!(bar.options().groups[0].collapsed);
    assert_eq!("closeable_tab_overflow_opened", overflow[0].name());
    assert!(bar.state().overflow_visible);
}
