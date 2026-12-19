use super::*;

#[test]
fn tabs_exposes_katana_workspace_tab_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = super::super::storybook_ui_option_contract::options_for_page(PAGE);
    let rows = super::super::storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert_eq!(
        &[
            "workspace tabs",
            "add close",
            "pin lock",
            "move reorder",
            "grouped tabs",
            "overflow menu",
            "active follow",
            "icon",
            "dirty",
            "closeable",
            "tone",
            "tooltip",
            "a11y label",
            "group color",
            "group collapse",
            "overflow width",
            "group auto expand"
        ],
        presets
    );
    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("add_tab", spec.action);
    assert_eq!("closeable_tab_added", spec.event);
    assert_eq!("tabs.add", spec.option);
    assert_eq!("notes.md", spec.after);
    assert_eq!("tabs.count=6 active=notes.md", spec.state);
}

#[test]
fn tabs_presets_render_distinct_lifecycle_states() {
    let workspace = StorybookVisual.render_preset(DARK_THEME, PAGE, WORKSPACE_PRESET, 0);
    let add_close = StorybookVisual.render_preset(DARK_THEME, PAGE, ADD_CLOSE_PRESET, 0);
    let pinned = StorybookVisual.render_preset(DARK_THEME, PAGE, PIN_PRESET, 0);
    let moved = StorybookVisual.render_preset(DARK_THEME, PAGE, MOVE_PRESET, 0);
    let grouped = StorybookVisual.render_preset(DARK_THEME, PAGE, GROUP_PRESET, 0);
    let overflow = StorybookVisual.render_preset(DARK_THEME, PAGE, OVERFLOW_PRESET, 0);
    let active_follow = StorybookVisual.render_preset(DARK_THEME, PAGE, ACTIVE_FOLLOW_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &workspace, &add_close) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &add_close, &pinned) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &pinned, &moved) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &moved, &grouped) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &grouped, &overflow) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &overflow, &active_follow) > BODY_DIFF_THRESHOLD);
}

#[test]
fn tabs_setting_option_adds_tab_and_repaints() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn tabs_preview_action_adds_tab() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn tabs_live_controls_cover_add_close_pin_move_group_and_overflow() -> Result<(), String> {
    let mut state = tabs_state();
    assert_tab_add_and_close(&mut state)?;
    assert_tab_pin_and_move(&mut state)?;
    assert_tab_group_and_overflow(&mut state)?;
    Ok(())
}

pub(super) fn assert_tab_add_and_close(state: &mut StorybookWindowState) -> Result<(), String> {
    click_control(state, TabsScreenAction::AddTab)?;
    assert!(
        state
            .screen_state
            .tabs
            .tabs
            .iter()
            .any(|tab| tab.id == "notes.md")
    );
    assert_eq!("closeable_tab_added", state.screen_state.last_event);

    click_control(state, TabsScreenAction::CloseActive)?;
    assert!(
        !state
            .screen_state
            .tabs
            .tabs
            .iter()
            .any(|tab| tab.id == "notes.md")
    );
    assert_eq!("closeable_tab_closed", state.screen_state.last_event);
    Ok(())
}

pub(super) fn assert_tab_pin_and_move(state: &mut StorybookWindowState) -> Result<(), String> {
    click_control(state, TabsScreenAction::TogglePinActive)?;
    assert!(active_tab(state)?.pinned);
    assert_eq!(
        "tabs.pinned=true left-fixed",
        state.screen_state.state_label
    );

    click_control(state, TabsScreenAction::CloseActive)?;
    assert!(active_tab(state)?.pinned);
    assert_eq!(
        "tabs.pinned=true close=blocked",
        state.screen_state.state_label
    );

    click_control(state, TabsScreenAction::TogglePinActive)?;
    let before_move_order: Vec<String> = tab_order(state).into_iter().map(str::to_string).collect();
    click_control(state, TabsScreenAction::MoveActiveRight)?;
    let order: Vec<String> = tab_order(state).into_iter().map(str::to_string).collect();
    assert_ne!(before_move_order, order);
    assert_eq!("closeable_tab_reordered", state.screen_state.last_event);
    Ok(())
}

pub(super) fn assert_tab_group_and_overflow(
    state: &mut StorybookWindowState,
) -> Result<(), String> {
    click_control(state, TabsScreenAction::GroupActive)?;
    assert_eq!(Some("docs"), active_tab(state)?.group_id.as_deref());
    assert_eq!("closeable_tab_group_changed", state.screen_state.last_event);

    click_control(state, TabsScreenAction::ToggleOverflow)?;
    assert!(state.screen_state.tabs.overflow_open);
    assert_eq!(
        "closeable_tab_overflow_opened",
        state.screen_state.last_event
    );
    Ok(())
}

pub(super) fn tabs_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

pub(super) fn active_tab(
    state: &StorybookWindowState,
) -> Result<&super::super::screen_state_tabs::TabsScreenTab, String> {
    require_some(state.screen_state.tabs.active_tab(), "active tab exists")
}

pub(super) fn tab_order(state: &StorybookWindowState) -> Vec<&str> {
    dedicated_tabs::tab_ids_for_test(&state.screen_state.tabs)
}
