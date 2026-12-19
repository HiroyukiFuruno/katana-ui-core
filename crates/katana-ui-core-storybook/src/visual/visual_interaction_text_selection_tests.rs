use super::window_interaction::{
    StorybookWindowState, apply_text_copy_shortcut_for_audit, apply_text_selection_drag_for_audit,
    apply_text_selection_press_for_test, copy_selected_text_to_clipboard_for_frame,
};

use super::{StorybookVisual, live_interaction_audit};

use crate::catalog::StoryPresetLabels;

use crate::test_assert::KucTestExpect;

use crate::visual::text_selection::{TextSelection, copy_payload_for_selection};

const DARK_THEME: &str = "dark";

const PAGE: &str = "text";

const ROLE_GRID_PRESET: &str = "role grid";

#[test]
fn live_audit_covers_text_selection_and_copy_for_text_page_only() {
    let scenarios = live_interaction_audit::text_selection_scenarios(PAGE);
    let has_drag = scenarios.iter().any(|scenario| {
        scenario.page == PAGE
            && scenario.operation == "text_drag_selection"
            && scenario.operation_kind == "drag"
            && scenario.action == "select_text"
            && scenario.event == "text_selection_changed"
            && scenario.passed
    });
    let has_copy = scenarios.iter().any(|scenario| {
        scenario.page == PAGE
            && scenario.operation == "text_keyboard_copy"
            && scenario.operation_kind == "keyboard"
            && scenario.action == "copy_selection"
            && scenario.event == "clipboard_copy"
            && scenario.passed
            && scenario.clipboard_text_len > 0
    });
    let has_zero_distance_noop = scenarios.iter().any(|scenario| {
        scenario.page == PAGE
            && scenario.operation == "text_zero_distance_drag_no_selection"
            && scenario.operation_kind == "drag"
            && scenario.action == "none"
            && scenario.event == "none"
            && scenario.passed
            && scenario.body_pixel_diff == 0
            && scenario.clipboard_text_len == 0
    });

    assert!(has_drag);
    assert!(has_copy);
    assert!(has_zero_distance_noop);
}

#[test]
fn live_audit_covers_text_paste_contract_for_text_surfaces() {
    let text_scenarios = live_interaction_audit::text_selection_scenarios("text");
    let text_input_scenarios = live_interaction_audit::text_selection_scenarios("text-input");
    let text_area_scenarios = live_interaction_audit::text_selection_scenarios("text-area");
    let text_paste_ignored = text_scenarios.iter().any(|scenario| {
        scenario.page == "text"
            && scenario.operation == "text_keyboard_paste"
            && scenario.operation_kind == "keyboard"
            && scenario.action == "none"
            && scenario.event == "none"
            && scenario.passed
    });
    let text_input_paste = text_input_scenarios.iter().any(|scenario| {
        scenario.page == "text-input"
            && scenario.operation == "text_keyboard_paste"
            && scenario.operation_kind == "keyboard"
            && scenario.action == "text_input_paste"
            && scenario.event == "clipboard_paste"
            && scenario.passed
    });
    let text_area_paste = text_area_scenarios.iter().any(|scenario| {
        scenario.page == "text-area"
            && scenario.operation == "text_keyboard_paste"
            && scenario.operation_kind == "keyboard"
            && scenario.action == "text_area_paste"
            && scenario.event == "clipboard_paste"
            && scenario.passed
    });

    assert!(text_paste_ignored, "display text must ignore paste");
    assert!(
        text_input_paste,
        "text-input must replace selection on paste"
    );
    assert!(
        text_area_paste,
        "text-area must replace grapheme selection on paste"
    );
}

#[path = "visual_interaction_text_selection_tests/storybook_text_selection.rs"]
mod storybook_text_selection;
