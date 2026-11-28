use super::dedicated_closeable_tab_strip;
use super::visual_interaction_closeable_tab_strip_context_support::{
    active_tab, click_open_context_command, closeable_state, open_tab_context_menu,
};

#[test]
fn closeable_tab_strip_context_menu_without_existing_groups_uses_direct_new_group_action()
-> Result<(), String> {
    let mut state = closeable_state();
    state.screen_state.tabs.groups.clear();
    open_tab_context_menu(&mut state, "scratch.md")?;
    let command_index = {
        let labels =
            dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs);
        assert!(labels.contains(&"新しいグループを作成"));
        assert!(!labels.contains(&"グループに追加"));
        label_index(&labels, "新しいグループを作成")?
    };
    click_open_context_command(&mut state, command_index)?;

    assert_eq!("tab_context_new_group", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);
    assert_eq!(
        Some("context-group"),
        state
            .screen_state
            .tabs
            .active_tab()
            .ok_or_else(|| "active tab is missing".to_string())?
            .group_id
            .as_deref()
    );
    Ok(())
}

#[test]
fn closeable_tab_strip_context_support_reports_missing_tab_and_active_tab() -> Result<(), String> {
    let mut state = closeable_state();
    let error = open_tab_context_menu(&mut state, "missing.md")
        .err()
        .ok_or_else(|| "missing tab must fail".to_string())?;
    assert_eq!("tab rect is missing for missing.md", error);
    assert_eq!(
        "scratch.md",
        super::visual_interaction_closeable_tab_strip_context_support::active_tab(&state)?.id
    );
    Ok(())
}

#[test]
fn closeable_tab_strip_context_support_reports_missing_active_tab_and_menu() -> Result<(), String> {
    let mut missing_active = closeable_state();
    missing_active.screen_state.tabs.active_tab_id = "missing".to_string();
    let active_error = active_tab(&missing_active)
        .err()
        .ok_or_else(|| "missing active tab must fail".to_string())?;
    assert_eq!("active tab is missing", active_error);

    let mut missing_menu = closeable_state();
    let menu_error = click_open_context_command(&mut missing_menu, 0)
        .err()
        .ok_or_else(|| "missing context menu must fail".to_string())?;
    assert_eq!("context menu rect is missing", menu_error);
    Ok(())
}

fn label_index(labels: &[&str], expected: &str) -> Result<usize, String> {
    labels
        .iter()
        .position(|label| *label == expected)
        .ok_or_else(|| expected.to_string())
}
