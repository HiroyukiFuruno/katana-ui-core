use super::*;

#[test]
fn tabs_context_menu_commands_apply_close_pin_and_group_actions() -> Result<(), String> {
    assert_tab_close_commands()?;
    assert_tab_pin_and_group_commands()?;
    Ok(())
}

pub(super) fn assert_tab_close_commands() -> Result<(), String> {
    let mut close_state = tabs_state();
    click_context_command(&mut close_state, "terminal", CLOSE_INDEX)?;
    assert_eq!("tab_context_close", close_state.screen_state.last_action);
    assert!(!has_tab(&close_state, "terminal"));

    let mut others_state = tabs_state();
    click_context_command(&mut others_state, "editor.rs", CLOSE_OTHERS_INDEX)?;
    assert_eq!(
        "tab_context_close_others",
        others_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "editor.rs"], tab_order(&others_state));

    let mut right_state = tabs_state();
    click_context_command(&mut right_state, "editor.rs", CLOSE_RIGHT_INDEX)?;
    assert_eq!(
        "tab_context_close_right",
        right_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "editor.rs"], tab_order(&right_state));

    let mut left_state = tabs_state();
    click_context_command(&mut left_state, "terminal", CLOSE_LEFT_INDEX)?;
    assert_eq!(
        "tab_context_close_left",
        left_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "terminal"], tab_order(&left_state));

    let mut all_state = tabs_state();
    click_context_command(&mut all_state, "scratch.md", CLOSE_ALL_INDEX)?;
    assert_eq!("tab_context_close_all", all_state.screen_state.last_action);
    assert_eq!(vec!["readme.md"], tab_order(&all_state));
    Ok(())
}

pub(super) fn assert_tab_pin_and_group_commands() -> Result<(), String> {
    let mut pin_state = tabs_state();
    click_context_command(&mut pin_state, "scratch.md", PIN_INDEX)?;
    assert_eq!("tab_context_pin", pin_state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_pin_changed",
        pin_state.screen_state.last_event
    );
    assert!(active_tab(&pin_state)?.pinned);

    let mut group_state = tabs_state();
    click_context_command(&mut group_state, "scratch.md", NEW_GROUP_INDEX)?;
    assert_eq!(
        "tab_context_new_group",
        group_state.screen_state.last_action
    );
    assert_eq!(
        "closeable_tab_group_changed",
        group_state.screen_state.last_event
    );
    assert_eq!(
        Some("context-group"),
        active_tab(&group_state)?.group_id.as_deref()
    );

    let mut existing_group_state = tabs_state();
    click_context_command(&mut existing_group_state, "scratch.md", DOCS_GROUP_INDEX)?;
    assert_eq!(
        "tab_context_move_group",
        existing_group_state.screen_state.last_action
    );
    assert_eq!(
        Some("docs"),
        active_tab(&existing_group_state)?.group_id.as_deref()
    );
    Ok(())
}

#[test]
fn tabs_context_menu_without_existing_groups_uses_direct_new_group_action() -> Result<(), String> {
    let mut state = tabs_state();
    state.screen_state.tabs.groups.clear();
    open_context_menu(&mut state, "scratch.md")?;
    let command_index = {
        let labels = dedicated_tabs::context_menu_labels_for_test(&state.screen_state.tabs);
        assert!(labels.contains(&"新しいグループを作成"));
        assert!(!labels.contains(&"グループに追加"));
        label_index(&labels, "新しいグループを作成")?
    };
    click_open_context_command(&mut state, command_index)?;

    assert_eq!("tab_context_new_group", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);
    assert_eq!(
        Some("context-group"),
        active_tab(&state)?.group_id.as_deref()
    );
    Ok(())
}

pub(super) fn label_index(labels: &[&str], expected: &str) -> Result<usize, String> {
    labels
        .iter()
        .position(|label| *label == expected)
        .ok_or_else(|| expected.to_string())
}

#[test]
fn tabs_context_menu_hides_group_commands_for_ungroupable_tab() -> Result<(), String> {
    let mut state = tabs_state();
    let scratch = state
        .screen_state
        .tabs
        .tabs
        .iter_mut()
        .find(|tab| tab.id == "scratch.md")
        .ok_or_else(|| "scratch tab is missing".to_string())?;
    scratch.groupable = false;
    open_context_menu(&mut state, "scratch.md")?;

    let labels = dedicated_tabs::context_menu_labels_for_test(&state.screen_state.tabs);
    assert!(!labels.contains(&"新しいグループを作成"));
    assert!(!labels.contains(&"グループに追加"));
    Ok(())
}

#[test]
fn tabs_context_menu_pin_removes_group_membership() -> Result<(), String> {
    let mut state = tabs_state();
    click_context_command(&mut state, "editor.rs", PIN_INDEX)?;

    assert_eq!("tab_context_pin", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);
    assert!(active_tab(&state)?.pinned);
    assert_eq!(None, active_tab(&state)?.group_id.as_deref());
    assert_eq!(
        vec![
            "readme.md",
            "editor.rs",
            "preview.rs",
            "scratch.md",
            "terminal"
        ],
        tab_order(&state)
    );
    Ok(())
}
