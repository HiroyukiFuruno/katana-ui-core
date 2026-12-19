use super::*;

#[test]
fn text_input_field_accepts_keyboard_input_after_focus() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let before = render_with_state(&state);
    let field = text_input_field_rect();

    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(state.screen_state.text_input_focused());
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('k')
    ));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('u')
    ));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('c')
    ));

    let after = render_with_state(&state);
    assert!(state.screen_state.text_input_value().ends_with("kuc"));
    assert_eq!("text_input_type", state.screen_state.last_action);
    assert_eq!("text_input_changed", state.screen_state.last_event);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn text_input_keyboard_requires_focus_and_commits_enter() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let initial_value = state.screen_state.text_input_value().to_string();

    assert!(!window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('x')
    ));
    assert_eq!(initial_value, state.screen_state.text_input_value());

    let field = text_input_field_rect();
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('x')
    ));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Backspace
    ));
    assert_eq!(initial_value, state.screen_state.text_input_value());
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Submit
    ));
    assert_eq!("input_commit", state.screen_state.last_action);
    assert_eq!("text_committed", state.screen_state.last_event);
    assert_eq!("value=typed", state.screen_state.state_label);
}

#[test]
fn text_input_icon_button_preset_emits_callback_action() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        preset_index: ICON_BUTTONS_PRESET,
        ..StorybookWindowState::default()
    };
    let before = render_with_state(&state);
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let rect = super::super::dedicated_dod_form_input_live::text_input_trailing_icon_button_rects(
        origin.x, origin.y,
    )[0];

    assert!(apply_click(&mut state, rect.x + 1, rect.y + 1));
    assert_eq!("text_input_icon_button", state.screen_state.last_action);
    assert_eq!(
        "text_input_icon_button_clicked",
        state.screen_state.last_event
    );
    assert_eq!("input.trailing_icon", state.screen_state.last_setting_value);

    let after = render_with_state(&state);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn text_input_light_and_dark_fields_use_theme_tokens() {
    for (theme_id, theme) in [
        (DARK_THEME, ThemeSnapshot::dark()),
        (LIGHT_THEME, ThemeSnapshot::light()),
    ] {
        let canvas = StorybookVisual.render_preset(theme_id, PAGE, VALUE_PRESET, 0);
        let colors = palette::VisualPalette::from_theme(&theme);
        let rect = preview_detail::component_action_hit_rect(PAGE);
        let field = super::super::dedicated_dod_form_input_live::search_field_rect(rect.x, rect.y);

        assert_eq!(Some(colors.border), pixel_at(&canvas, field.x, field.y));
        assert_eq!(
            Some(colors.surface),
            pixel_at(
                &canvas,
                field.x + FIELD_FILL_SAMPLE_X_OFFSET,
                field.y + FIELD_FILL_SAMPLE_Y_OFFSET
            )
        );
    }
}
