use super::*;

#[test]
fn text_area_field_accepts_keyboard_input_after_focus() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let before = render_with_state(&state);
    let field = text_area_field_rect();

    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(state.screen_state.text_area_focused());
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('k')
    ));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('u')
    ));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('c')
    ));

    let after = render_with_state(&state);
    assert!(state.screen_state.text_area_value().ends_with("kuc"));
    assert_eq!("text_area_type", state.screen_state.last_action);
    assert_eq!("text_area_changed", state.screen_state.last_event);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn text_area_keyboard_requires_focus_backspaces_and_commits_enter() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let initial_value = state.screen_state.text_area_value().to_string();

    assert!(!window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('x')
    ));
    assert_eq!(initial_value, state.screen_state.text_area_value());

    let field = text_area_field_rect();
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('x')
    ));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Backspace
    ));
    assert_eq!(initial_value, state.screen_state.text_area_value());
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Submit
    ));
    assert_eq!("text_area_submit", state.screen_state.last_action);
    assert_eq!("text_area_submitted", state.screen_state.last_event);
    assert_eq!("value=typed", state.screen_state.state_label);
}

#[test]
fn text_area_keyboard_state_is_preset_scoped() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let initial_value = state.screen_state.text_area_value().to_string();
    let field = text_area_field_rect();

    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('z')
    ));
    assert!(state.screen_state.text_area_value().ends_with('z'));

    state.select_preset(1);
    assert_eq!(initial_value, state.screen_state.text_area_value());

    state.select_preset(0);
    assert!(state.screen_state.text_area_value().ends_with('z'));
}

#[test]
fn text_area_focus_cursor_blinks_inside_field() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let value = state.screen_state.text_area_value();
    let line = value.lines().last().unwrap_or_default();
    let line_index = value.lines().count().saturating_sub(1);
    let caret = super::super::dedicated_dod_form_input_live::text_area_caret_rect(
        origin.x,
        origin.y,
        measured_body_width(line),
        line_index,
    );
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());

    let inactive = render_with_state(&state);
    assert_eq!(Some(colors.surface), pixel_at(&inactive, caret.x, caret.y));

    let field = text_area_field_rect();
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    let active = render_with_state(&state);
    assert_eq!(Some(colors.accent), pixel_at(&active, caret.x, caret.y));

    assert!(
        state
            .screen_state
            .update_text_area_caret_visibility(CARET_HIDDEN_FRAME)
    );
    let hidden = render_with_state(&state);
    assert_eq!(Some(colors.surface), pixel_at(&hidden, caret.x, caret.y));
}

pub(super) fn render_with_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn text_area_field_rect() -> LayoutRect {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    super::super::dedicated_dod_form_input_live::text_area_rect(rect.x, rect.y)
}

pub(super) fn clear_action_rect() -> LayoutRect {
    let rect = preview_detail::component_action_hit_rect(PAGE);
    super::super::dedicated_dod_form_input_live::text_area_clear_action_rect(rect.x, rect.y)
}

pub(super) fn measured_body_width(value: &str) -> usize {
    let facade = UiCoreFacade::default();
    let text = super::super::text::TextRenderer::load(&facade, "body");
    text.measure_width(value, LABEL_SIZE)
}

pub(super) fn rect_inside(inner: LayoutRect, outer: LayoutRect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.right() <= outer.right()
        && inner.bottom() <= outer.bottom()
}
