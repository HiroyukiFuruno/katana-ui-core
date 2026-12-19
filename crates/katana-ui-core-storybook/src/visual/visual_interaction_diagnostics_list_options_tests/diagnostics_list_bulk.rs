use super::*;

#[test]
fn diagnostics_list_inspector_options_mutate_filter_bulk_and_fix_preview_semantic_state()
-> Result<(), String> {
    for &(setting, expected_state, expected_value) in expected_states() {
        let mut state = page_state();
        let before = render_state(&state);
        click_option(&mut state, setting)?;
        let after = render_state(&state);

        assert_eq!(setting, state.screen_state.last_setting);
        assert_eq!(
            "settings_diagnostics_option",
            state.screen_state.last_action
        );
        assert_eq!("molecule_settings_changed", state.screen_state.last_event);
        assert_eq!(expected_value, state.screen_state.last_setting_value);
        assert_eq!(expected_state, state.screen_state.state_label);
        assert_diagnostics_list_runtime(setting, &state);
        assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
    }
    Ok(())
}

#[test]
fn diagnostics_list_window_interaction_keeps_filter_bulk_fix_preview_instance_isolated()
-> Result<(), String> {
    let mut state = page_state();
    state.select_instance(PRIMARY_INSTANCE);
    let before = render_state(&state);

    click_component(&mut state);

    assert_eq!(1, state.screen_state.action_count);
    assert_eq!("diagnostic_fix_preview", state.screen_state.last_action);
    assert_eq!(
        "diagnostic_fix_preview_toggled",
        state.screen_state.last_event
    );
    assert_eq!("preview=true", state.screen_state.state_label);
    assert!(state.screen_state.live.diagnostics_list.has_fix_preview());
    assert_eq!(
        "diagnostic_fix_preview",
        state.screen_state.live.diagnostics_list.callback_action()
    );

    apply_primary_diagnostics_options(&mut state)?;
    let primary = state.screen_state.clone();
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(&state)) > 0);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!(0, state.screen_state.action_count);
    assert_eq!("idle", state.screen_state.state_label);
    assert!(!state.screen_state.live.diagnostics_list.has_error_filter());
    assert!(!state.screen_state.live.diagnostics_list.has_bulk_applied());
    assert!(
        !state
            .screen_state
            .live
            .diagnostics_list
            .has_bulk_preview_open()
    );
    assert!(!state.screen_state.live.diagnostics_list.has_fix_preview());

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary, state.screen_state);
    Ok(())
}

pub(super) fn apply_primary_diagnostics_options(
    state: &mut StorybookWindowState,
) -> Result<(), String> {
    click_option(state, "diagnostics.severity_filter")?;
    assert!(state.screen_state.live.diagnostics_list.has_error_filter());
    let _ = state
        .screen_state
        .live
        .diagnostics_list
        .apply_action(DiagnosticsListStoryAction::OpenBulkPreview);
    assert!(
        state
            .screen_state
            .live
            .diagnostics_list
            .has_bulk_preview_open()
    );
    click_option(state, "diagnostics.bulk_action")?;
    assert!(state.screen_state.live.diagnostics_list.has_bulk_applied());
    assert!(
        !state
            .screen_state
            .live
            .diagnostics_list
            .has_bulk_preview_open()
    );
    assert_eq!(
        "diagnostic_bulk_apply",
        state.screen_state.live.diagnostics_list.callback_action()
    );
    click_option(state, "diagnostics.fix_preview")?;
    assert!(!state.screen_state.live.diagnostics_list.has_fix_preview());
    Ok(())
}

#[test]
fn diagnostics_list_live_operations_select_jump_focus_hover_and_keep_scroll() {
    let mut state = page_state();
    let target = preview_detail::component_action_hit_rect(PAGE);
    assert_diagnostics_component_click(&mut state);
    assert_diagnostics_hover(&mut state, target);
    assert_diagnostics_focus(&mut state, target);
    assert_diagnostics_keyboard_navigation(&mut state);
    assert_diagnostics_scroll(&mut state, target);
}

pub(super) fn assert_diagnostics_component_click(state: &mut StorybookWindowState) {
    let before = render_state(state);
    click_component(state);
    assert_eq!("diagnostic_fix_preview", state.screen_state.last_action);
    assert!(state.screen_state.live.diagnostics_list.has_fix_preview());
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
}

pub(super) fn assert_diagnostics_hover(
    state: &mut StorybookWindowState,
    target: super::super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(apply_hover_at(
        state,
        target.x + target.width / 2,
        target.y + target.height / 2
    ));
    assert_eq!("diagnostic_hover_item", state.screen_state.last_action);
    assert_eq!("hover_start", state.screen_state.last_event);
    assert!(state.screen_state.preview_hovered);
    assert!(state.screen_state.live.diagnostics_list.hovered);
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
}

pub(super) fn click_component(state: &mut StorybookWindowState) {
    let rect = preview_detail::component_action_hit_rect(PAGE);

    assert!(apply_click(state, rect.x + 1, rect.y + 1));
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}
