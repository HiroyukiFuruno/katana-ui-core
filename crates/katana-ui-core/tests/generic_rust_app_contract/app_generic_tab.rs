use super::*;

#[test]
fn generic_app_inputs_keep_internal_state_per_instance() {
    let mut search = Input::new("Search").value("initial");
    let title = Input::new("Title").value("title");
    let action = UiAction::input_value(search.state_id().clone(), "query");

    let result = search.apply_action(&action);

    assert!(result.handled);
    assert_eq!("query", search.state_snapshot().interaction.value);
    assert_eq!("title", title.state_snapshot().interaction.value);
    assert_ne!(search.state_id(), title.state_id());
}

#[test]
fn generic_app_closeable_tab_child_state_id_survives_reorder() -> Result<(), String> {
    let mut tabs = CloseableTabStrip::new("workspace")
        .stable_state_id("generic.tabs")
        .tab(CloseableTab::new("home", "Home"))
        .tab(CloseableTab::new("editor", "Editor"))
        .tab(CloseableTab::new("preview", "Preview"));
    let before = rendered_tab_state_id(&tabs, "Editor")?;

    tabs.apply_action(CloseableTabStripAction::MoveTab {
        tab_id: CloseableTabId::new("editor"),
        to_visual_index: 0,
    });
    let after = rendered_tab_state_id(&tabs, "Editor")?;

    assert_eq!("generic.tabs:closeable-tab:editor", before.as_str());
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn generic_app_readonly_input_rejects_write_actions() {
    let mut readonly = Input::new("Readonly").value("locked").readonly(true);
    let action = UiAction::input_value(readonly.state_id().clone(), "changed");

    let result = readonly.apply_action(&action);

    assert!(!result.handled);
    assert_eq!("locked", readonly.state_snapshot().interaction.value);
}

#[test]
fn generic_app_readonly_input_allows_selection_without_write_mutation() {
    let mut readonly = Input::new("Readonly").value("locked").readonly(true);
    let selection = UiAction::cursor_selection(readonly.state_id().clone(), 4, 1, 4);

    let result = readonly.apply_action(&selection);

    assert!(result.handled);
    assert_eq!("locked", result.after.value);
    assert_eq!(4, result.after.cursor);
    assert_eq!(1, result.after.selection_start);
    assert_eq!(4, result.after.selection_end);
}

#[test]
fn generic_app_readonly_text_area_allows_selection_and_submit_without_write_mutation() {
    let mut readonly = TextArea::new("Readonly").value("locked").readonly(true);

    let write = readonly.apply_action(&UiAction::input_value(
        readonly.state_id().clone(),
        "changed",
    ));
    let selection = readonly.apply_action(&UiAction::cursor_selection(
        readonly.state_id().clone(),
        4,
        1,
        4,
    ));
    let submit = readonly.apply_text_area_action(TextAreaAction::Submit);

    assert!(!write.handled);
    assert!(selection.handled);
    assert!(submit.handled);
    assert_eq!("locked", readonly.state().value);
    assert_eq!(4, readonly.state().caret);
    assert_eq!(1, readonly.state().selection.start);
    assert_eq!(4, readonly.state().selection.end);
}

#[test]
fn generic_app_tabs_can_follow_externally_selected_tab_by_scroll() {
    let measured = vec![
        MeasuredCloseableTab::new("home", 80),
        MeasuredCloseableTab::new("editor", 70),
        MeasuredCloseableTab::new("preview", 90),
        MeasuredCloseableTab::new("logs", 60),
    ];

    let plan = CloseableTabScrollPlanner::follow_active(
        CloseableTabScrollConfig::new(160, 0),
        &measured,
        Some(&CloseableTabId::new("preview")),
    );

    assert!(plan.overflow_scroll_enabled);
    assert!(plan.active_tab_visible);
    assert_eq!(80, plan.scroll_x);
}

#[test]
fn generic_app_tab_scroll_handles_absent_left_and_already_visible_active_tabs() {
    let measured = vec![
        MeasuredCloseableTab::new("home", 80),
        MeasuredCloseableTab::new("editor", 80),
        MeasuredCloseableTab::new("preview", 80),
    ];

    let absent = CloseableTabScrollPlanner::follow_active(
        CloseableTabScrollConfig::new(100, 999),
        &measured,
        None,
    );
    assert_eq!(140, absent.scroll_x);
    assert!(!absent.active_tab_visible);

    let missing = CloseableTabScrollPlanner::follow_active(
        CloseableTabScrollConfig::new(100, 10),
        &measured,
        Some(&CloseableTabId::new("missing")),
    );
    assert_eq!(10, missing.scroll_x);
    assert!(!missing.active_tab_visible);

    let left = CloseableTabScrollPlanner::follow_active(
        CloseableTabScrollConfig::new(100, 100),
        &measured,
        Some(&CloseableTabId::new("home")),
    );
    assert_eq!(0, left.scroll_x);
    assert!(left.active_tab_visible);

    let visible = CloseableTabScrollPlanner::follow_active(
        CloseableTabScrollConfig::new(100, 70),
        &measured,
        Some(&CloseableTabId::new("editor")),
    );
    assert_eq!(70, visible.scroll_x);
    assert!(visible.active_tab_visible);
}

pub(super) fn rendered_tab_state_id(
    tabs: &CloseableTabStrip,
    title: &str,
) -> Result<UiStateId, String> {
    UiNode::from(tabs.clone())
        .children()
        .iter()
        .find(|child| child.props().label == title)
        .map(|child| child.props().state_id.clone())
        .ok_or_else(|| format!("tab `{title}` must render"))
}
