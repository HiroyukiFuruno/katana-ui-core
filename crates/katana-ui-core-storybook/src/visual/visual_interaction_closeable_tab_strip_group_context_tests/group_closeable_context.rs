use super::*;

#[test]
fn closeable_tab_strip_group_context_support_reports_missing_group() -> Result<(), String> {
    let mut state =
        super::super::visual_interaction_closeable_tab_strip_context_support::closeable_state();
    let error = open_group_context_menu(&mut state, "missing-group")
        .err()
        .ok_or_else(|| "missing group must fail".to_string())?;
    assert_eq!("group rect is missing", error);
    Ok(())
}

#[test]
fn closeable_tab_strip_group_header_context_menu_uses_real_core_commands() -> Result<(), String> {
    let mut state = closeable_state();
    open_group_context_menu(&mut state, "docs")?;

    assert_eq!("group_context_menu", state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_group_context_menu_opened",
        state.screen_state.last_event
    );
    assert_eq!(
        group_menu_labels(),
        dedicated_closeable_tab_strip::context_menu_labels_for_test(&state.screen_state.tabs)
    );

    click_open_context_command(&mut state, 0)?;
    assert_eq!("group_context_rename", state.screen_state.last_action);
    assert_eq!("closeable_tab_group_renamed", state.screen_state.last_event);
    assert!(
        state
            .screen_state
            .tabs
            .groups
            .iter()
            .any(|group| group.id == "docs" && group.title == "Reference")
    );

    open_group_context_menu(&mut state, "docs")?;
    click_open_context_command(&mut state, GROUP_COLLAPSE_INDEX)?;
    assert_eq!("group_context_toggle", state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_group_collapse_changed",
        state.screen_state.last_event
    );
    assert!(
        state
            .screen_state
            .tabs
            .groups
            .iter()
            .any(|group| group.id == "docs" && group.collapsed)
    );
    Ok(())
}

#[test]
fn closeable_tab_strip_group_context_menu_applies_color_and_close() -> Result<(), String> {
    let mut color_state = closeable_state();
    open_group_context_menu(&mut color_state, "docs")?;
    click_open_context_command(&mut color_state, GROUP_COLOR_INDEX)?;
    assert_eq!("group_context_color", color_state.screen_state.last_action);
    assert_eq!(
        "closeable_tab_group_color_changed",
        color_state.screen_state.last_event
    );
    assert!(
        color_state
            .screen_state
            .tabs
            .groups
            .iter()
            .any(|group| group.id == "docs" && group.color == 0x5aa65a)
    );

    let mut close_state = closeable_state();
    open_group_context_menu(&mut close_state, "docs")?;
    click_open_context_command(&mut close_state, GROUP_CLOSE_INDEX)?;
    assert_eq!(
        "group_context_close_group",
        close_state.screen_state.last_action
    );
    assert_eq!(
        "closeable_tab_group_removed",
        close_state.screen_state.last_event
    );
    assert!(!has_tab(&close_state, "editor.rs"));
    assert!(!has_tab(&close_state, "preview.rs"));
    Ok(())
}

#[test]
fn closeable_tab_strip_group_header_context_menu_moves_ungroups_and_uses_rendered_item_ids()
-> Result<(), String> {
    assert_group_rename_uses_rendered_id()?;
    assert_group_move_command()?;
    assert_group_ungroup_command()?;
    Ok(())
}

pub(super) fn assert_group_rename_uses_rendered_id() -> Result<(), String> {
    let mut id_route_state = closeable_state();
    open_group_context_menu(&mut id_route_state, "docs")?;
    id_route_state
        .screen_state
        .tabs
        .context_menu
        .as_mut()
        .ok_or_else(|| "group context menu is missing".to_string())?
        .items[1]
        .id = "rename".to_string();
    click_open_context_command(&mut id_route_state, 1)?;
    assert_eq!(
        "group_context_rename",
        id_route_state.screen_state.last_action
    );
    assert_eq!(
        "closeable_tab_group_renamed",
        id_route_state.screen_state.last_event
    );
    Ok(())
}

pub(super) fn group_menu_labels() -> Vec<&'static str> {
    vec![
        "グループ名を変更",
        "グループ色を変更",
        "グループを折りたたむ",
        "グループを移動",
        "グループ解除",
        "グループを閉じる",
    ]
}
