use super::*;

#[test]
fn text_input_exposes_leaf_presets_options_and_input_commit_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert!(presets.contains(&"readonly"));
    assert!(presets.contains(&"placeholder"));
    assert!(presets.contains(&"icon slot"));
    assert!(presets.contains(&"search icon"));
    assert!(presets.contains(&"icon buttons"));
    assert!(presets.contains(&"disabled"));
    assert!(presets.contains(&"clear action"));
    assert!(presets.contains(&"submit enter"));
    assert_eq!("input_commit", spec.action);
    assert_eq!("text_committed", spec.event);
    assert_eq!("interaction.value", spec.option);
    assert_eq!("typed 日本語", spec.after);
    assert_eq!("value=typed", spec.state);
}

#[test]
fn text_input_presets_render_distinct_input_bodies() {
    let value = StorybookVisual.render_preset(DARK_THEME, PAGE, VALUE_PRESET, 0);
    let ime = StorybookVisual.render_preset(DARK_THEME, PAGE, IME_PRESET, 0);
    let readonly = StorybookVisual.render_preset(DARK_THEME, PAGE, READONLY_PRESET, 0);
    let placeholder = StorybookVisual.render_preset(DARK_THEME, PAGE, PLACEHOLDER_PRESET, 0);
    let reserved = StorybookVisual.render_preset(DARK_THEME, PAGE, RESERVED_SLOT_PRESET, 0);
    let icon = StorybookVisual.render_preset(DARK_THEME, PAGE, LEADING_ICON_PRESET, 0);
    let buttons = StorybookVisual.render_preset(DARK_THEME, PAGE, ICON_BUTTONS_PRESET, 0);
    let invalid = StorybookVisual.render_preset(DARK_THEME, PAGE, INVALID_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &value, &ime) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &ime, &readonly) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &readonly, &placeholder) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &placeholder, &reserved) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &reserved, &icon) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &icon, &buttons) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &buttons, &invalid) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &invalid, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn text_input_setting_option_updates_input_style() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn text_input_preview_action_updates_committed_value_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn text_input_readonly_preset_blocks_keyboard_and_keeps_preset_state_isolated() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let field = text_input_field_rect();

    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('q')
    ));
    let editable_value = state.screen_state.text_input_value().to_string();

    state.select_preset(READONLY_PRESET);
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    let readonly_value = state.screen_state.text_input_value().to_string();

    assert_eq!("readonly value", readonly_value);
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Character('x')
    ));
    assert_eq!(readonly_value, state.screen_state.text_input_value());
    assert_eq!(
        "text_input_readonly_blocked",
        state.screen_state.last_action
    );
    assert_eq!("text_input_readonly_ignored", state.screen_state.last_event);
    assert!(window_interaction::apply_text_input_key(
        &mut state,
        TextInputKey::Backspace
    ));
    assert_eq!(readonly_value, state.screen_state.text_input_value());

    state.select_preset(VALUE_PRESET);
    assert_eq!(editable_value, state.screen_state.text_input_value());
}

#[test]
fn text_input_runtime_state_is_keyed_by_instance() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };

    state
        .screen_state
        .register_text_input_focus_for("text-input.first", "first", false);
    assert!(
        state
            .screen_state
            .register_text_input_character_for("text-input.first", '1', false)
    );
    state
        .screen_state
        .register_text_input_focus_for("text-input.second", "second", false);
    assert!(
        state
            .screen_state
            .register_text_input_character_for("text-input.second", '2', false)
    );

    assert_eq!(
        "first1",
        state.screen_state.text_input_value_for("text-input.first")
    );
    assert_eq!(
        "second2",
        state.screen_state.text_input_value_for("text-input.second")
    );
}

pub(super) fn render_with_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn text_input_field_rect() -> super::super::layout_metrics::LayoutRect {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    super::super::dedicated_dod_form_input_live::search_field_rect(rect.x, rect.y)
}
