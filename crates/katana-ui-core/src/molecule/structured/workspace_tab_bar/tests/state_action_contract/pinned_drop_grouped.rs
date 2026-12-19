use super::*;

#[test]
fn pinned_tabs_are_leading_and_unpinned_cannot_drop_into_pinned_area() {
    let bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("main", "Main"))
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("settings", "Settings"));
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert_eq!(vec!["pinned", "main", "settings"], visual_ids);
    assert!(!WorkspaceTabDropRules::can_accept(
        &bar.options().tabs,
        &WorkspaceTabId::new("main"),
        0
    ));
    assert!(WorkspaceTabDropRules::can_accept(
        &bar.options().tabs,
        &WorkspaceTabId::new("main"),
        1
    ));
}

#[test]
fn pinning_grouped_tab_removes_group_membership_and_moves_to_fixed_region() -> Result<(), String> {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .group(WorkspaceTabGroup::new("docs", "Docs"))
        .tab(WorkspaceTab::new("readme", "Readme").pinned(true))
        .tab(WorkspaceTab::new("editor", "Editor").group_id("docs"))
        .tab(WorkspaceTab::new("preview", "Preview").group_id("docs"))
        .tab(WorkspaceTab::new("scratch", "Scratch"));

    let events = bar.apply_action(WorkspaceTabBarAction::PinTab {
        tab_id: WorkspaceTabId::new("editor"),
    });
    let visual_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();
    let editor = bar
        .options()
        .tabs
        .iter()
        .find(|tab| tab.id == WorkspaceTabId::new("editor"))
        .ok_or_else(|| "editor tab exists".to_string())?;

    assert!(editor.pinned);
    assert_eq!(None, editor.group_id);
    assert_eq!(vec!["readme", "editor", "preview", "scratch"], visual_ids);
    assert_eq!(
        vec![
            WorkspaceTabBarEvent::TabPinChanged {
                tab_id: WorkspaceTabId::new("editor"),
                pinned: true
            },
            WorkspaceTabBarEvent::TabGroupChanged {
                tab_id: WorkspaceTabId::new("editor"),
                group_id: None
            }
        ],
        events
    );
    Ok(())
}

#[test]
fn drop_rules_keep_grouped_prefix_and_pinned_region_distinct() {
    let tabs = vec![
        WorkspaceTab::new("draft", "Draft").group_id("docs"),
        WorkspaceTab::new("pinned", "Pinned").pinned(true),
        WorkspaceTab::new("loose", "Loose"),
    ];

    assert!(!WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("missing"),
        0
    ));
    assert!(!WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("draft"),
        0
    ));
    assert!(WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("draft"),
        1
    ));
    assert!(!WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("loose"),
        0
    ));
    assert!(!WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("loose"),
        1
    ));
    assert!(WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("loose"),
        2
    ));
    assert!(WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("pinned"),
        0
    ));
    assert!(!WorkspaceTabDropRules::can_accept(
        &tabs,
        &WorkspaceTabId::new("pinned"),
        1
    ));
}

#[test]
fn context_menu_bulk_close_actions_keep_pinned_and_request_dirty_confirmation() {
    let mut bar = WorkspaceTabBar::new("Workspace")
        .tab(WorkspaceTab::new("pinned", "Pinned").pinned(true))
        .tab(WorkspaceTab::new("left", "Left"))
        .tab(WorkspaceTab::new("active", "Active"))
        .tab(WorkspaceTab::new("dirty", "Dirty").dirty(true))
        .tab(WorkspaceTab::new("right", "Right"))
        .active_tab_id("active");

    let events = bar.apply_action(WorkspaceTabBarAction::CloseOthers {
        tab_id: WorkspaceTabId::new("active"),
    });
    let remaining_ids: Vec<&str> = bar
        .visual_tabs()
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();
    let event_names: Vec<&str> = events.iter().map(WorkspaceTabBarEvent::name).collect();

    assert_eq!(vec!["pinned", "active", "dirty"], remaining_ids);
    assert_eq!(
        vec![
            "closeable_tab_close_requested",
            "closeable_tab_closed",
            "closeable_tab_closed"
        ],
        event_names
    );
    assert_eq!(
        Some(&WorkspaceTabId::new("dirty")),
        bar.state().pending_close_confirm.as_ref()
    );
    assert_eq!(
        Some(&WorkspaceTabId::new("active")),
        bar.state().active_tab_id.as_ref()
    );
}
