use super::*;

#[test]
fn closeable_tab_component_action_handles_restore_group_close_unpin_and_noops() {
    let mut tabs = CloseableTabStrip::new("workspace")
        .stable_state_id("generic.tabs.component")
        .group(CloseableTabGroup::new("docs", "Docs"))
        .tab(
            CloseableTab::new("editor", "Editor")
                .group_id("docs")
                .pinned(true),
        )
        .tab(CloseableTab::new("preview", "Preview").group_id("docs"));
    let target = tabs.state().state_id.clone();

    let wrong_target = ComponentAction::apply_action(
        &mut tabs,
        &UiAction::tab_select(UiStateId::new("other-tabs"), "preview"),
    );
    let unsupported =
        ComponentAction::apply_action(&mut tabs, &UiAction::set_value(target.clone(), "ignored"));
    let out_of_range =
        ComponentAction::apply_action(&mut tabs, &UiAction::set_selected_index(target.clone(), 99));
    let unpinned = ComponentAction::apply_action(
        &mut tabs,
        &UiAction::tab_pin(target.clone(), "editor", false),
    );
    let closed =
        ComponentAction::apply_action(&mut tabs, &UiAction::tab_close(target.clone(), "preview"));
    let restored =
        ComponentAction::apply_action(&mut tabs, &UiAction::tab_restore_closed(target.clone()));
    let group_closed =
        ComponentAction::apply_action(&mut tabs, &UiAction::tab_close_group(target, "docs"));

    assert!(!wrong_target.handled);
    assert!(!unsupported.handled);
    assert!(!out_of_range.handled);
    assert!(unpinned.handled);
    assert!(closed.handled);
    assert!(restored.handled);
    assert!(group_closed.handled);
    assert!(tabs.options().tabs.is_empty());
}

#[test]
fn disclosure_action_builders_keep_row_and_tooltip_sources() {
    let target = UiStateId::new("disclosure");

    assert!(matches!(
        UiAction::accordion_row_toggle(target.clone()),
        UiAction::Press {
            target: actual,
            source: katana_ui_core::interaction::UiActionSource::AccordionRow
        } if actual == target
    ));
    assert!(matches!(
        UiAction::tooltip_toggle(target.clone()),
        UiAction::Press {
            target: actual,
            source: katana_ui_core::interaction::UiActionSource::Tooltip
        } if actual == target
    ));
}

#[test]
fn generic_app_tabs_keep_endpoint_close_noops_and_non_closeable_tabs() {
    let mut right_tabs = CloseableTabStrip::new("Workspace")
        .tab(CloseableTab::new("home", "Home"))
        .tab(CloseableTab::new("editor", "Editor"));
    let right_events = right_tabs.apply_action(CloseableTabStripAction::CloseToRight {
        tab_id: CloseableTabId::new("editor"),
    });

    let mut left_tabs = CloseableTabStrip::new("Workspace")
        .tab(CloseableTab::new("home", "Home"))
        .tab(CloseableTab::new("editor", "Editor"));
    let left_events = left_tabs.apply_action(CloseableTabStripAction::CloseToLeft {
        tab_id: CloseableTabId::new("home"),
    });

    let mut protected_tabs = CloseableTabStrip::new("Workspace")
        .tab(CloseableTab::new("home", "Home").pinned(true))
        .tab(CloseableTab::new("fixed", "Fixed").closeable(false))
        .tab(CloseableTab::new("editor", "Editor"));
    let close_all_events = protected_tabs.apply_action(CloseableTabStripAction::CloseAll);
    let remaining_ids: Vec<&str> = protected_tabs
        .options()
        .tabs
        .iter()
        .map(|tab| tab.id.as_str())
        .collect();

    assert!(right_events.is_empty());
    assert!(left_events.is_empty());
    assert_eq!(2, right_tabs.options().tabs.len());
    assert_eq!(2, left_tabs.options().tabs.len());
    assert_eq!(vec!["home", "fixed"], remaining_ids);
    assert_eq!(
        vec![CloseableTabStripEvent::TabClosed {
            tab_id: CloseableTabId::new("editor")
        }],
        close_all_events
    );
}

#[test]
fn generic_app_tabs_emit_typed_events_for_pin_and_group_changes() {
    let mut tabs = support::generic_tabs();

    let pinned = tabs.apply_action(CloseableTabStripAction::PinTab {
        tab_id: CloseableTabId::new("editor"),
    });
    let pinned_group_rejected = tabs.apply_action(CloseableTabStripAction::MoveToGroup {
        tab_id: CloseableTabId::new("editor"),
        target: CloseableTabGroupTarget::NewGroup(CloseableTabGroup::new("blocked", "Blocked")),
    });
    let grouped = tabs.apply_action(CloseableTabStripAction::MoveToGroup {
        tab_id: CloseableTabId::new("preview"),
        target: CloseableTabGroupTarget::NewGroup(CloseableTabGroup::new("notes", "Notes")),
    });

    assert_eq!(
        vec![
            CloseableTabStripEvent::TabPinChanged {
                tab_id: CloseableTabId::new("editor"),
                pinned: true
            },
            CloseableTabStripEvent::TabGroupChanged {
                tab_id: CloseableTabId::new("editor"),
                group_id: None
            }
        ],
        pinned
    );
    assert!(pinned_group_rejected.is_empty());
    assert_eq!(
        vec![
            CloseableTabStripEvent::GroupCreated {
                group_id: CloseableTabGroupId::new("notes")
            },
            CloseableTabStripEvent::TabGroupChanged {
                tab_id: CloseableTabId::new("preview"),
                group_id: Some(CloseableTabGroupId::new("notes"))
            }
        ],
        grouped
    );
}
