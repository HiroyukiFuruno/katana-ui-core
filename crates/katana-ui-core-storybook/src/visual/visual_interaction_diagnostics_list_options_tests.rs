#[path = "visual_interaction_diagnostics_list_options_tests/runtime.rs"]
mod runtime;

use runtime::assert_diagnostics_list_runtime;

use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::diagnostics_list_operation::DiagnosticsListStoryAction;

use super::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_diagnostics_list_scroll_for_audit, apply_hover_at, focus_clickable_at_for_audit,
};

use super::{layout_metrics, preview_detail, render, storybook_ui_option_contract};

const PAGE: &str = "diagnostics-list";

const PRIMARY_INSTANCE: &str = "diagnostics-list.primary";

const SECONDARY_INSTANCE: &str = "diagnostics-list.secondary";

fn assert_diagnostics_focus(
    state: &mut StorybookWindowState,
    target: super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(focus_clickable_at_for_audit(
        state,
        target.x + 4,
        target.y + 4
    ));
    assert_eq!("diagnostic_focus_list", state.screen_state.last_action);
    assert_eq!("diagnostic_selected", state.screen_state.last_event);
    assert_eq!("focus=syntax-error", state.screen_state.state_label);
    assert!(state.screen_state.is_button_focused());
    assert!(state.screen_state.live.diagnostics_list.focused);
    assert!(state.screen_state.live.diagnostics_list.selected_item());
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
}

fn assert_diagnostics_keyboard_navigation(state: &mut StorybookWindowState) {
    let before = render_state(state);
    assert!(apply_clickable_keyboard_activation_for_audit(state));
    assert_eq!(
        "diagnostic_keyboard_navigate",
        state.screen_state.last_action
    );
    assert_eq!("diagnostic_jump_requested", state.screen_state.last_event);
    assert_eq!("jump=syntax-error", state.screen_state.state_label);
    assert!(
        state
            .screen_state
            .live
            .diagnostics_list
            .keyboard_navigated()
    );
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
}

fn assert_diagnostics_scroll(
    state: &mut StorybookWindowState,
    target: super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(apply_diagnostics_list_scroll_for_audit(
        state,
        target.x + 4,
        target.y + 4
    ));
    assert_eq!("diagnostic_scroll_retained", state.screen_state.last_action);
    assert_eq!(
        "diagnostic_visible_range_kept",
        state.screen_state.last_event
    );
    assert_eq!("scroll=selection-retained", state.screen_state.state_label);
    assert!(state.screen_state.live.diagnostics_list.scroll_retained());
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
}

fn expected_states() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            "diagnostics.group_by",
            "diagnostics.group_by=Source",
            "Source",
        ),
        (
            "diagnostics.sort_by",
            "diagnostics.sort_by=Location",
            "Location",
        ),
        (
            "diagnostics.severity_filter",
            "diagnostics.severity_filter=Error",
            "Error",
        ),
        (
            "diagnostics.wrap_error_navigation",
            "diagnostics.wrap_error_navigation=false",
            "false",
        ),
        (
            "diagnostics.virtualization",
            "diagnostics.virtualization=Windowed",
            "Windowed",
        ),
        (
            "diagnostics.bulk_action",
            "diagnostics.bulk_action=Apply",
            "Apply",
        ),
        (
            "diagnostics.fix_preview",
            "diagnostics.fix_preview=Collapsed",
            "Collapsed",
        ),
    ]
}

fn click_option(state: &mut StorybookWindowState, setting: &str) -> Result<(), String> {
    let index = option_index(setting)?;
    let row = layout_metrics::inspector_setting_row_hit_rect(index);

    assert!(apply_click(state, row.x + 1, row.y + 1));
    Ok(())
}

fn option_index(setting: &str) -> Result<usize, String> {
    storybook_ui_option_contract::options_for_page(PAGE)
        .iter()
        .position(|option| option.setting == setting)
        .ok_or_else(|| format!("missing diagnostics-list option `{setting}`"))
}

fn page_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}

#[path = "visual_interaction_diagnostics_list_options_tests/diagnostics_list_bulk.rs"]
mod diagnostics_list_bulk;
use diagnostics_list_bulk::render_state;
