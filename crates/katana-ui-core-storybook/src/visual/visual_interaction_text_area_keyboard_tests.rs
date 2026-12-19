use super::layout_metrics::LayoutRect;

use super::visual_interaction_test_support::{
    component_body_pixel_diff, pixel_at, rect_pixel_diff,
};

use super::window_interaction::{StorybookWindowState, TextAreaKey, apply_click};

use super::{palette, preview_detail, render, window_interaction};

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::theme::ThemeSnapshot;

const PAGE: &str = "text-area";

const BODY_DIFF_THRESHOLD: usize = 80;

const CARET_HIDDEN_FRAME: usize = 30;

const CLEAR_ACTION_PRESET: usize = 12;

const DISABLED_PRESET: usize = 16;

const RUNTIME_MARKER_HEIGHT: usize = 4;

const LABEL_SIZE: f32 = 10.0;

#[test]
fn text_area_disabled_blocks_keyboard_backspace_and_clear_storybook_routes() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        preset_index: DISABLED_PRESET,
        ..StorybookWindowState::default()
    };
    let field = text_area_field_rect();

    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    let disabled_value = state.screen_state.text_area_value().to_string();
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('x')
    ));
    assert_eq!(disabled_value, state.screen_state.text_area_value());
    assert_disabled_blocked(&state);

    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Backspace
    ));
    assert_eq!(disabled_value, state.screen_state.text_area_value());
    assert_disabled_blocked(&state);

    state.select_preset(CLEAR_ACTION_PRESET);
    state.screen_state.register_settings_contract_change(
        PAGE,
        super::storybook_ui_option_contract::StorybookUiOptionContract::new(
            "text_area.disabled",
            "false",
            "true",
        ),
    );
    let clear = clear_action_rect();
    assert!(apply_click(&mut state, clear.x + 1, clear.y + 1));
    assert_eq!(disabled_value, state.screen_state.text_area_value());
    assert_disabled_blocked(&state);
}

#[test]
fn text_area_caret_touches_measured_line_edge() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let line = "abcdefb";
    let value_width = measured_body_width(line);
    let caret = super::dedicated_dod_form_input_live::text_area_caret_rect(
        origin.x,
        origin.y,
        value_width,
        0,
    );

    assert_eq!(
        origin.x + super::dedicated_dod_form_input_live::TEXT_AREA_LINE_X + value_width,
        caret.x
    );
}

#[test]
fn text_area_status_and_runtime_marker_stay_inside_frame() {
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let frame = LayoutRect::new(
        origin.x,
        origin.y,
        super::dedicated_dod_common::AREA_WIDTH,
        super::dedicated_dod_common::AREA_HEIGHT,
    );
    let field = super::dedicated_dod_form_input_live::text_area_rect(origin.x, origin.y);

    assert_eq!(super::dedicated_dod_common::AREA_HEIGHT, origin.height);
    assert!(rect_inside(field, frame));
    for rect in super::dedicated_dod_form_input_live::text_area_status_rects(origin.x, origin.y) {
        assert!(rect_inside(rect, frame));
        assert!(!rect.overlaps(field));
    }

    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let before = render_with_state(&state);
    assert!(apply_click(&mut state, field.x + 1, field.y + 1));
    assert!(window_interaction::apply_text_area_key(
        &mut state,
        TextAreaKey::Character('x')
    ));
    let after = render_with_state(&state);
    let marker = LayoutRect::new(
        origin.x,
        origin.bottom() - RUNTIME_MARKER_HEIGHT,
        origin.width,
        1,
    );
    let outside = LayoutRect::new(origin.x, origin.bottom(), origin.width, 1);

    assert!(rect_pixel_diff(marker, &before, &after) > 0);
    assert_eq!(0, rect_pixel_diff(outside, &before, &after));
}

fn assert_disabled_blocked(state: &StorybookWindowState) {
    assert_eq!("text_area_disabled_blocked", state.screen_state.last_action);
    assert_eq!("text_area_disabled_ignored", state.screen_state.last_event);
    assert_eq!("text_area.disabled", state.screen_state.last_setting);
    assert_eq!("true", state.screen_state.last_setting_value);
    assert_eq!("disabled=true", state.screen_state.state_label);
}

#[path = "visual_interaction_text_area_keyboard_tests/area_text_field.rs"]
mod area_text_field;
use area_text_field::{
    clear_action_rect, measured_body_width, rect_inside, render_with_state, text_area_field_rect,
};
