use super::*;

#[test]
fn unknown_group_tabs_render_with_stable_child_state() {
    let bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("orphan", "Orphan").group_id("missing"));
    let node = UiNode::from(bar);

    assert_eq!(1, node.children().len());
    assert_eq!(UiNodeKind::CloseableTab, node.children()[0].kind());
    assert!(
        node.children()[0]
            .props()
            .state_id
            .as_str()
            .contains("orphan")
    );
}

#[test]
fn pinned_tabs_are_before_grouped_tabs_and_bulk_close_uses_that_visual_order() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("draft", "Draft").group_id("docs"))
        .tab(WorkspaceTab::new("loose", "Loose"));
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["pinned", "draft", "loose"], visual_ids);

    let events = bar.apply_action(WorkspaceTabBarAction::CloseToRight {
        tab_id: WorkspaceTabId::new("pinned"),
    });
    let remaining_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("draft")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("loose")
            }
        ],
        events
    );
    assert_eq!(vec!["pinned"], remaining_ids);
}

#[test]
fn visual_tabs_keep_pinned_before_declared_group_order() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("feature", "Feature"))
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("docs-a", "Docs A").group_id("docs"))
        .tab(WorkspaceTab::new("feature-a", "Feature A").group_id("feature"))
        .tab(WorkspaceTab::new("orphan", "Orphan").group_id("missing"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("loose", "Loose"));
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();
    let node = UiNode::from(bar.clone());
    let child_labels: Vec<&str> = node
        .children()
        .iter()
        .map(|child| child.props().label.as_str())
        .collect();

    assert_eq!(
        vec!["pinned", "feature-a", "docs-a", "orphan", "loose"],
        visual_ids
    );
    assert_eq!(
        vec![
            "Pinned",
            "Feature",
            "Feature A",
            "Docs",
            "Docs A",
            "Orphan",
            "Loose"
        ],
        child_labels
    );

    let closed = bar.apply_action(WorkspaceTabBarAction::CloseToRight {
        tab_id: WorkspaceTabId::new("feature-a"),
    });
    let remaining_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("docs-a")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("orphan")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("loose")
            }
        ],
        closed
    );
    assert_eq!(vec!["pinned", "feature-a"], remaining_ids);
}

#[test]
fn pinned_tabs_stay_fixed_until_unpinned_before_close() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .active_tab_id("pinned");

    let blocked = bar.apply_action(WorkspaceTabBarAction::CloseTab {
        tab_id: WorkspaceTabId::new("pinned"),
    });
    let unpinned = bar.apply_action(WorkspaceTabBarAction::UnpinTab {
        tab_id: WorkspaceTabId::new("pinned"),
    });
    let closed = bar.apply_action(WorkspaceTabBarAction::CloseTab {
        tab_id: WorkspaceTabId::new("pinned"),
    });

    assert!(blocked.is_empty());
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabPinChanged {
            tab_id: WorkspaceTabId::new("pinned"),
            pinned: false
        }],
        unpinned
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabClosed {
            tab_id: WorkspaceTabId::new("pinned")
        }],
        closed
    );
    assert!(bar.options().tabs.is_empty());
}
