use super::*;

#[test]
fn command_palette_inspector_options_mutate_query_highlight_provider_semantic_state()
-> Result<(), String> {
    for &(setting, expected_state, expected_value) in expected_states() {
        let mut state = page_state();
        let before = render_state(&state);
        click_option(&mut state, setting)?;
        let after = render_state(&state);

        assert_eq!(setting, state.screen_state.last_setting);
        assert_eq!(
            "settings_command_palette_option",
            state.screen_state.last_action
        );
        assert_eq!("molecule_settings_changed", state.screen_state.last_event);
        assert_eq!(expected_value, state.screen_state.last_setting_value);
        assert_eq!(expected_state, state.screen_state.state_label);
        assert_command_palette_runtime(setting, &state);
        assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
    }
    Ok(())
}

#[test]
fn command_palette_window_interaction_keeps_query_and_highlight_instance_isolated()
-> Result<(), String> {
    let mut state = page_state();

    state.select_instance(PRIMARY_INSTANCE);
    click_option(&mut state, "command_palette.query")?;
    let primary_preset = state.preset_index;
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("command_palette.query=theme", primary.state_label);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("idle", state.screen_state.state_label);
    click_option(&mut state, "command_palette.highlight")?;
    let secondary_preset = state.preset_index;
    let secondary = state.screen_state.clone();
    let secondary_canvas = render_state(&state);
    assert_eq!("command_palette.highlight=2", secondary.state_label);

    state.select_preset(primary_preset);
    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.state_label, state.screen_state.state_label);

    state.select_preset(secondary_preset);
    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!(secondary.state_label, state.screen_state.state_label);
    assert!(
        component_body_pixel_diff(PAGE, &primary_canvas, &secondary_canvas) > 0,
        "command-palette query/highlight state must be instance-local"
    );
    Ok(())
}

#[test]
fn command_palette_live_focus_hover_keyboard_execute_and_close_use_core_actions() {
    let mut keyboard_state = page_state();
    assert_command_palette_hover();
    assert_command_palette_focus(&mut keyboard_state);
    assert_command_palette_keyboard_execution(&mut keyboard_state);
    assert_command_palette_keyboard_close(&mut keyboard_state);
}

pub(super) fn assert_command_palette_hover() {
    let mut state = page_state();
    let before = render_state(&state);
    assert!(apply_hover_at(&mut state, command_x(), command_y()));
    let after = render_state(&state);
    assert_eq!("command_palette_hover", state.screen_state.last_action);
    assert_eq!("command_palette_hovered", state.screen_state.last_event);
    assert_eq!("hover=true", state.screen_state.state_label);
    assert!(state.screen_state.preview_hovered);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_command_palette_focus(state: &mut StorybookWindowState) {
    let before = render_state(state);
    assert!(focus_clickable_at_for_audit(
        state,
        command_x(),
        command_y()
    ));
    let after = render_state(state);
    assert_eq!("command_palette_focus", state.screen_state.last_action);
    assert_eq!("command_palette_focused", state.screen_state.last_event);
    assert_eq!("focus=true", state.screen_state.state_label);
    assert!(state.screen_state.is_button_focused());
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_command_palette_keyboard_close(state: &mut StorybookWindowState) {
    let before = render_state(state);
    assert!(apply_command_palette_escape_for_audit(state));
    let after = render_state(state);
    assert_eq!(
        "command_palette_keyboard_close",
        state.screen_state.last_action
    );
    assert_eq!("command_palette_closed", state.screen_state.last_event);
    assert_eq!("closed=true", state.screen_state.state_label);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_command_palette_runtime(setting: &str, state: &StorybookWindowState) {
    let command_palette = &state.screen_state.live.command_palette;
    let options = command_palette.option_state();
    match setting {
        "command_palette.query" => {
            assert_eq!("theme", command_palette.query());
            assert_eq!(Some(2), command_palette.highlighted_index());
            assert_eq!("command_palette_query", command_palette.callback_action());
        }
        "command_palette.highlight" => {
            assert_eq!(Some(2), command_palette.highlighted_index());
            assert_eq!(
                "command_palette_highlight",
                command_palette.callback_action()
            );
        }
        "command_palette.row_count" => {
            assert_eq!(50, options.row_count);
            assert_eq!(50, command_palette.row_count());
        }
        "command_palette.provider_group" => {
            assert!(options.provider_group_workspace_editor_app);
            assert_eq!(
                "command_palette_provider_group",
                command_palette.callback_action()
            );
        }
        "command_palette.shortcut_display" => {
            assert!(!options.shortcut_display_visible);
            assert_eq!(
                "command_palette_shortcut_display",
                command_palette.callback_action()
            );
        }
        _ => {}
    }
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn command_x() -> usize {
    super::super::preview_detail::component_action_hit_rect(PAGE).x + COMPONENT_HIT_INSET
}
