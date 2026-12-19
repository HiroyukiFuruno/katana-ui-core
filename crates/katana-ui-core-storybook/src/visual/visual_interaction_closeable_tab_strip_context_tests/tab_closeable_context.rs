use super::*;

#[test]
fn closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands() -> Result<(), String> {
    assert_tab_closure_commands()?;
    assert_tab_group_commands()?;
    Ok(())
}

pub(super) fn assert_tab_closure_commands() -> Result<(), String> {
    let mut close_state = closeable_state();
    click_tab_context_command(&mut close_state, "terminal", CLOSE_INDEX)?;
    assert_eq!("tab_context_close", close_state.screen_state.last_action);
    assert!(!has_tab(&close_state, "terminal"));

    let mut others_state = closeable_state();
    click_tab_context_command(&mut others_state, "editor.rs", CLOSE_OTHERS_INDEX)?;
    assert_eq!(
        "tab_context_close_others",
        others_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "editor.rs"], tab_order(&others_state));

    let mut right_state = closeable_state();
    click_tab_context_command(&mut right_state, "editor.rs", CLOSE_RIGHT_INDEX)?;
    assert_eq!(
        "tab_context_close_right",
        right_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "editor.rs"], tab_order(&right_state));

    let mut left_state = closeable_state();
    click_tab_context_command(&mut left_state, "terminal", CLOSE_LEFT_INDEX)?;
    assert_eq!(
        "tab_context_close_left",
        left_state.screen_state.last_action
    );
    assert_eq!(vec!["readme.md", "terminal"], tab_order(&left_state));

    let mut all_state = closeable_state();
    click_tab_context_command(&mut all_state, "scratch.md", CLOSE_ALL_INDEX)?;
    assert_eq!("tab_context_close_all", all_state.screen_state.last_action);
    assert_eq!(vec!["readme.md"], tab_order(&all_state));
    Ok(())
}

pub(super) fn assert_tab_group_commands() -> Result<(), String> {
    let mut pin_state = closeable_state();
    click_tab_context_command(&mut pin_state, "scratch.md", PIN_INDEX)?;
    assert_eq!("tab_context_pin", pin_state.screen_state.last_action);
    assert!(active_tab(&pin_state)?.pinned);

    let mut new_group_state = closeable_state();
    click_tab_context_command(&mut new_group_state, "scratch.md", NEW_GROUP_INDEX)?;
    assert_eq!(
        "tab_context_new_group",
        new_group_state.screen_state.last_action
    );
    assert_eq!(
        Some("context-group"),
        active_tab(&new_group_state)?.group_id.as_deref()
    );

    let mut existing_group_state = closeable_state();
    click_tab_context_command(&mut existing_group_state, "scratch.md", DOCS_GROUP_INDEX)?;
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
fn closeable_tab_strip_context_menu_moves_to_selected_existing_group() -> Result<(), String> {
    let mut state = closeable_state();
    state
        .screen_state
        .tabs
        .groups
        .push(super::super::screen_state_tabs::TabsScreenGroup {
            id: "review".to_string(),
            title: "Review".to_string(),
            color: 0x5aa65a,
            collapsed: false,
        });
    open_tab_context_menu(&mut state, "scratch.md")?;
    let labels =
        dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs);
    assert_eq!("グループに追加", labels[MOVE_TO_GROUP_INDEX]);
    let review_index = labels
        .iter()
        .position(|label| *label == "Review")
        .ok_or_else(|| "Review group menu item is missing".to_string())?;
    click_open_context_command(&mut state, review_index)?;

    assert_eq!("tab_context_move_group", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);
    assert_eq!(Some("review"), active_tab(&state)?.group_id.as_deref());
    Ok(())
}

#[test]
fn closeable_tab_strip_context_menu_hides_group_commands_for_ungroupable_tab() -> Result<(), String>
{
    let mut state = closeable_state();
    let scratch = state
        .screen_state
        .tabs
        .tabs
        .iter_mut()
        .find(|tab| tab.id == "scratch.md")
        .ok_or_else(|| "scratch tab is missing".to_string())?;
    scratch.groupable = false;
    open_tab_context_menu(&mut state, "scratch.md")?;

    let labels =
        dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs);
    assert!(!labels.contains(&"新しいグループを作成"));
    assert!(!labels.contains(&"グループに追加"));
    Ok(())
}

#[test]
fn closeable_tab_strip_context_menu_pin_removes_group_membership() -> Result<(), String> {
    let mut state = closeable_state();
    click_tab_context_command(&mut state, "editor.rs", PIN_INDEX)?;

    assert_eq!("tab_context_pin", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);
    assert!(active_tab(&state)?.pinned);
    assert_eq!(None, active_tab(&state)?.group_id.as_deref());
    Ok(())
}

#[test]
fn closeable_tab_strip_context_menu_restores_last_closed_tab() -> Result<(), String> {
    let mut state = closeable_state();
    click_tab_context_command(&mut state, "terminal", CLOSE_INDEX)?;
    assert!(!has_tab(&state, "terminal"));

    open_tab_context_menu(&mut state, "scratch.md")?;
    click_open_context_command(&mut state, RESTORE_CLOSED_INDEX)?;

    assert_eq!("tab_context_restore_closed", state.screen_state.last_action);
    assert_eq!("closeable_tab_restored", state.screen_state.last_event);
    assert!(has_tab(&state, "terminal"));
    assert_eq!("terminal", active_tab(&state)?.id);
    Ok(())
}
