use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, focus_clickable_at_for_audit,
};

use super::{dedicated_dod_form_binary_choice_live, palette, preview_detail, render};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const PAGE: &str = "checkbox";

const CLICK_OFFSET: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const CHECKBOX_ACCENT: u32 = 0x569cd6;

const CHECKBOX_GLYPH: u32 = 0xf8fafc;

#[test]
fn checkbox_keyboard_toggle_requires_focus_and_uses_core_checked_state() {
    let mut state = checkbox_state();

    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));
    assert_eq!(
        "checkbox_keyboard_without_focus",
        state.screen_state.last_action
    );
    assert_eq!("checkbox_keyboard_ignored", state.screen_state.last_event);
    assert_eq!("focused=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());

    let row = checkbox_row();
    assert!(focus_clickable_at_for_audit(
        &mut state,
        row.x + CLICK_OFFSET,
        row.y + CLICK_OFFSET
    ));
    let before = render_checkbox(&state);
    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));
    let after = render_checkbox(&state);

    assert_eq!("checkbox_keyboard_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=true", state.screen_state.state_label);
    assert!(state.screen_state.is_checkbox_checked());
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn checkbox_keyboard_second_toggle_removes_checked_mark_and_state() {
    let mut state = checkbox_state();
    let row = checkbox_row();
    let mark = checkbox_mark();
    assert!(focus_clickable_at_for_audit(
        &mut state,
        row.x + CLICK_OFFSET,
        row.y + CLICK_OFFSET
    ));
    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));
    let checked = render_checkbox(&state);
    assert!(state.screen_state.is_checkbox_checked());
    assert!(count_color_in_rect(&checked, mark, CHECKBOX_ACCENT) > 0);
    assert!(count_color_in_rect(&checked, mark, CHECKBOX_GLYPH) > 0);

    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));
    let unchecked = render_checkbox(&state);

    assert_eq!("checkbox_keyboard_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=true after=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());
    assert_eq!(0, count_color_in_rect(&unchecked, mark, CHECKBOX_ACCENT));
    assert_eq!(0, count_color_in_rect(&unchecked, mark, CHECKBOX_GLYPH));
}

#[test]
fn checkbox_control_toggle_and_reset_update_mark_and_state_together() {
    let mut state = checkbox_state();
    let toggle = checkbox_toggle_control();
    let reset = checkbox_reset_control();
    let mark = checkbox_mark();

    assert!(apply_click(
        &mut state,
        toggle.x + CLICK_OFFSET,
        toggle.y + CLICK_OFFSET
    ));
    let checked = render_checkbox(&state);
    assert_eq!("checkbox_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=true", state.screen_state.state_label);
    assert!(state.screen_state.is_checkbox_checked());
    assert!(count_color_in_rect(&checked, mark, CHECKBOX_ACCENT) > 0);
    assert!(count_color_in_rect(&checked, mark, CHECKBOX_GLYPH) > 0);

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_OFFSET,
        reset.y + CLICK_OFFSET
    ));
    let unchecked = render_checkbox(&state);
    assert_eq!("checkbox_reset", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=true after=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());
    assert_eq!(0, count_color_in_rect(&unchecked, mark, CHECKBOX_ACCENT));
    assert_eq!(0, count_color_in_rect(&unchecked, mark, CHECKBOX_GLYPH));
}

fn checkbox_mark() -> super::layout_metrics::LayoutRect {
    checkbox_mark_at(0)
}

fn checkbox_mark_at(index: usize) -> super::layout_metrics::LayoutRect {
    let component = preview_detail::component_action_hit_rect(PAGE);
    dedicated_dod_form_binary_choice_live::checkbox_mark_rect(index, component.x, component.y)
}

fn checkbox_toggle_control() -> super::layout_metrics::LayoutRect {
    let component = preview_detail::component_action_hit_rect(PAGE);
    dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(component.x, component.y)
}

fn checkbox_reset_control() -> super::layout_metrics::LayoutRect {
    let component = preview_detail::component_action_hit_rect(PAGE);
    dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(component.x, component.y)
}

fn count_color_in_rect(
    canvas: &super::Canvas,
    rect: super::layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    (rect.y..rect.bottom())
        .flat_map(|y| (rect.x..rect.right()).map(move |x| (x, y)))
        .filter(|(x, y)| pixel_at(canvas, *x, *y) == Some(color))
        .count()
}

fn pixel_at(canvas: &super::Canvas, x: usize, y: usize) -> Option<u32> {
    if x >= canvas.width() || y >= canvas.height() {
        return None;
    }
    Some(canvas.pixels()[y * canvas.width() + x])
}

#[path = "visual_interaction_checkbox_operation_tests/checkbox_row_hover.rs"]
mod checkbox_row_hover;
use checkbox_row_hover::{checkbox_row, checkbox_state, render_checkbox};
