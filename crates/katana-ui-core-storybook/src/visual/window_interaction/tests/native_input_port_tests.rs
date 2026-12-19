use super::super::{
    PanelScrollDragTarget, StorybookWindowInput, StorybookWindowState, TabsDragTarget,
    apply_mouse_click, apply_scroll, apply_text_paste_shortcut_for_audit,
    copy_selected_text_to_clipboard_for_frame, write_clipboard_payload,
};

use crate::test_assert::KucTestExpect;

use crate::visual::panel_scroll_state::{PanelScrollOffsets, PanelScrollRegion};

use crate::visual::{
    Canvas, dedicated_dod_form_input_live, dedicated_tabs, panel_scrollbars, preview_detail,
};

use minifb::MouseButton;

const SURFACE_SIZE: (usize, usize) = (1440, 920);

#[derive(Debug, Clone)]
struct FakeWindowInput {
    scroll: Option<(f32, f32)>,
    mouse: Option<(f32, f32)>,
    left_down: bool,
    right_down: bool,
    size: (usize, usize),
}

#[test]
fn clipboard_copy_rejects_missing_and_empty_rendered_selections() {
    let frame = Canvas::new(40, 20, 0);
    let mut state = StorybookWindowState::default();
    assert!(!copy_selected_text_to_clipboard_for_frame(
        &mut state, &frame
    ));

    state.text_selection_start = Some((0, 0));
    state.text_selection_end = Some((20, 10));
    assert!(!copy_selected_text_to_clipboard_for_frame(
        &mut state, &frame
    ));
    assert!(!apply_text_paste_shortcut_for_audit(&mut state));

    fn failing_writer(_payload: &str) -> Result<(), std::io::Error> {
        Err(std::io::Error::other("clipboard unavailable"))
    }
    write_clipboard_payload("selected", Some(failing_writer));
}

#[test]
fn mouse_input_port_covers_text_selection_release_and_empty_drag_boundaries() {
    let frame = Canvas::new(SURFACE_SIZE.0, SURFACE_SIZE.1, 0);
    let mut released = StorybookWindowState {
        selected_page: "text",
        text_selection_start: Some((10, 10)),
        ..StorybookWindowState::default()
    };
    let mut left_was_down = true;
    let mut right_was_down = false;
    assert!(!apply_mouse_click(
        &FakeWindowInput::default(),
        &mut released,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));
    assert_eq!(None, released.text_selection_start);

    let mut empty_drag = StorybookWindowState {
        selected_page: "text",
        ..StorybookWindowState::default()
    };
    left_was_down = true;
    assert!(!apply_mouse_click(
        &held_at(30, 30),
        &mut empty_drag,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));
}

#[path = "native_input_port_tests/input_fake_window.rs"]
mod input_fake_window;
use input_fake_window::{held_at, press};

#[path = "native_input_port_tests/drag_input_mouse.rs"]
mod drag_input_mouse;
