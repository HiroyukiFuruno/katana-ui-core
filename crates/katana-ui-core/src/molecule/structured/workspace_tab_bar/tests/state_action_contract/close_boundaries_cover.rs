use super::*;

#[test]
fn workspace_history_add_without_activation_and_non_active_close_cover_boundaries() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("active", "Active"))
        .tab(WorkspaceTab::new("other", "Other"))
        .active_tab_id("active");

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabAdded {
            tab_id: WorkspaceTabId::new("background"),
        }],
        bar.apply_action(WorkspaceTabBarAction::AddTab {
            tab: WorkspaceTab::new("background", "Background"),
            activate: false,
        })
    );
    assert_eq!(
        Some("active"),
        bar.state()
            .active_tab_id
            .as_ref()
            .map(WorkspaceTabId::as_str)
    );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabClosed {
            tab_id: WorkspaceTabId::new("other"),
        }],
        bar.apply_action(WorkspaceTabBarAction::CloseTab {
            tab_id: WorkspaceTabId::new("other"),
        })
    );

    let mut history = WorkspaceTabBar::new("History");
    for index in 0..=super::super::super::state::MAX_RECENTLY_CLOSED_TABS {
        history = history.recently_closed_tab(WorkspaceTab::new(
            format!("closed-{index}"),
            format!("Closed {index}"),
        ));
    }
    assert_eq!(
        super::super::super::state::MAX_RECENTLY_CLOSED_TABS,
        history.state().recently_closed_tabs.len()
    );
    assert_eq!(
        "closed-1",
        history.state().recently_closed_tabs[0].tab.id.as_str()
    );
}

#[test]
fn workspace_group_mutations_cover_already_pinned_and_dirty_close_boundaries() {
    let mut already_pinned_grouped = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(
            WorkspaceTab::new("pinned", "Pinned")
                .pinned(true)
                .group_id("docs"),
        );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabGroupChanged {
            tab_id: WorkspaceTabId::new("pinned"),
            group_id: None,
        }],
        already_pinned_grouped.apply_action(WorkspaceTabBarAction::PinTab {
            tab_id: WorkspaceTabId::new("pinned"),
        })
    );

    let mut dirty_group = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(
            WorkspaceTab::new("dirty", "Dirty")
                .dirty(true)
                .group_id("docs"),
        );
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabCloseRequested {
            tab_id: WorkspaceTabId::new("dirty"),
        }],
        dirty_group.apply_action(WorkspaceTabBarAction::CloseGroup {
            group_id: WorkspaceTabGroupId::new("docs"),
        })
    );
    assert_eq!(1, dirty_group.options().groups.len());

    let mut unpinned = WorkspaceTabBar::new("Workspace").tab(WorkspaceTab::new("tab", "Tab"));
    assert_eq!(
        vec![WorkspaceTabBarEvent::TabPinChanged {
            tab_id: WorkspaceTabId::new("tab"),
            pinned: true,
        }],
        unpinned.apply_action(WorkspaceTabBarAction::PinTab {
            tab_id: WorkspaceTabId::new("tab"),
        })
    );
}

#[test]
fn close_to_right_after_pin_uses_pinned_before_group_visual_order() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("readme", "Readme").pinned(true))
        .tab(WorkspaceTab::new("editor", "Editor").group_id("docs"))
        .tab(WorkspaceTab::new("preview", "Preview").group_id("docs"))
        .tab(WorkspaceTab::new("scratch", "Scratch"))
        .tab(WorkspaceTab::new("terminal", "Terminal"));

    let pinned = bar.apply_action(WorkspaceTabBarAction::PinTab {
        tab_id: WorkspaceTabId::new("scratch"),
    });
    let pinned_order: Vec<String> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str().to_string())
        .collect();
    let closed = bar.apply_action(WorkspaceTabBarAction::CloseToRight {
        tab_id: WorkspaceTabId::new("scratch"),
    });
    let remaining_ids: Vec<String> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str().to_string())
        .collect();

    assert_eq!(
        vec![WorkspaceTabBarEvent::TabPinChanged {
            tab_id: WorkspaceTabId::new("scratch"),
            pinned: true
        }],
        pinned
    );
    assert_eq!(
        vec!["readme", "scratch", "editor", "preview", "terminal"],
        pinned_order
    );
    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("editor")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("preview")
            },
            WorkspaceTabBarEvent::TabClosed {
                tab_id: WorkspaceTabId::new("terminal")
            }
        ],
        closed
    );
    assert_eq!(vec!["readme", "scratch"], remaining_ids);
}
