use super::StorybookVisual;

use super::{
    StorybookWindowRuntime, apply_runtime_tick, apply_runtime_tick_for_frame,
    finish_modal_window_run, render_frame_for_scale, window_height_for_canvas,
    window_runtime_for_page, window_state_for_selected_page, window_width_for_canvas,
};

use crate::test_assert::KucTestExpect;

use crate::visual::canvas::Canvas;

use crate::visual::render::StorybookFrameRenderer;

use crate::visual::window_cursor::StorybookCursorPort;

use crate::visual::window_frame::parse_storybook_scale_factor;

use crate::visual::window_interaction::StorybookWindowInput;

use crate::visual::window_interaction::StorybookWindowState;

use crate::visual::window_keyboard::StorybookKeyboardInput;

use crate::visual::window_mouse_trace::MouseTraceWindow;

use minifb::{CursorStyle, Key, MouseButton};

#[derive(Default)]
struct FakeRuntimeWindow {
    open: bool,
    size: (usize, usize),
    mouse_position: Option<(f32, f32)>,
    mouse_buttons: Vec<MouseButton>,
    keys_down: Vec<Key>,
    keys_pressed: Vec<Key>,
    updates: usize,
    waits: usize,
    fail_update: bool,
    last_frame_size: Option<(usize, usize)>,
    fallback_cursor: Option<CursorStyle>,
    pointing_hand: usize,
}

impl super::StorybookRuntimeWindow for FakeRuntimeWindow {
    type Error = &'static str;

    fn is_open(&self) -> bool {
        self.open
    }

    fn update_frame(&mut self, frame: &Canvas) -> Result<(), Self::Error> {
        if self.fail_update {
            return Err("frame update failed");
        }
        self.updates += 1;
        self.last_frame_size = Some((frame.width(), frame.height()));
        Ok(())
    }

    fn wait_for_next_frame(&mut self) {
        self.waits += 1;
    }
}

#[test]
fn single_window_loop_runs_keyboard_render_present_update_and_wait_headlessly() {
    let mut window = FakeRuntimeWindow {
        open: true,
        size: (720, 460),
        keys_pressed: vec![Key::Tab, Key::Space],
        ..FakeRuntimeWindow::default()
    };
    let mut renderer = StorybookFrameRenderer::new();
    let state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };

    super::run_single_window(
        &mut window,
        &mut renderer,
        Canvas::new(1440, 920, 0),
        1,
        state,
    )
    .kuc_expect("headless port must present one frame");

    assert_eq!(1, window.updates);
    assert_eq!(1, window.waits);
    assert_eq!(Some((720, 460)), window.last_frame_size);
}

#[test]
fn fake_runtime_window_ports_report_pointer_buttons_size_and_cursor_updates() {
    let mut window = FakeRuntimeWindow {
        size: (320, 200),
        mouse_position: Some((12.0, 24.0)),
        mouse_buttons: vec![MouseButton::Left],
        ..FakeRuntimeWindow::default()
    };

    assert_eq!(
        Some((12.0, 24.0)),
        StorybookWindowInput::mouse_position(&window)
    );
    assert!(StorybookWindowInput::mouse_down(&window, MouseButton::Left));
    assert_eq!((320, 200), MouseTraceWindow::size(&window));
    assert_eq!(Some((12.0, 24.0)), MouseTraceWindow::mouse_pos(&window));
    assert!(MouseTraceWindow::left_down(&window));

    StorybookCursorPort::set_fallback_cursor(&mut window, CursorStyle::Arrow);
    StorybookCursorPort::set_pointing_hand_cursor(&mut window);
    assert_eq!(Some(CursorStyle::Arrow), window.fallback_cursor);
    assert_eq!(1, window.pointing_hand);
}

#[path = "tests/runtime_window_fake.rs"]
mod runtime_window_fake;

#[path = "tests/runtime_window_progress.rs"]
mod runtime_window_progress;
