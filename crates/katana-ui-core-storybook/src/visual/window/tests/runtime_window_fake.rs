use super::*;
use crate::visual::window::window_apply_runtime::clear_hover;

#[test]
fn eframe_pages_dispatch_to_their_actual_runtimes() {
    assert_eq!(
        StorybookWindowRuntime::TextSurface,
        window_runtime_for_page("text-area")
    );
    assert_eq!(
        StorybookWindowRuntime::CommandChrome,
        window_runtime_for_page("command-chrome")
    );
    assert_eq!(
        StorybookWindowRuntime::Canvas,
        window_runtime_for_page("text-input")
    );
}

#[test]
fn parse_storybook_scale_factor_is_strict_for_supported_values() {
    assert_eq!(Some(1.0), parse_storybook_scale_factor("1"));
    assert_eq!(Some(2.0), parse_storybook_scale_factor("2"));
    assert_eq!(None, parse_storybook_scale_factor("0"));
    assert_eq!(None, parse_storybook_scale_factor("3"));
    assert_eq!(None, parse_storybook_scale_factor("invalid"));
}

#[test]
fn runtime_tick_does_not_mutate_non_progress_pages() {
    let mut state = window_state_for_selected_page("button");

    assert!(!apply_runtime_tick(&mut state));
    assert_eq!(65, state.screen_state.progress_percent());
    assert_eq!("none", state.screen_state.last_action);
}

#[test]
fn progress_runtime_tick_does_not_overwrite_user_activation_frame() {
    let mut state = window_state_for_selected_page("progress-bar");
    state.screen_state.register_progress_bar_change();
    let percent_after_click = state.screen_state.progress_percent();

    assert!(!apply_runtime_tick_for_frame(&mut state, true));
    assert_eq!(percent_after_click, state.screen_state.progress_percent());
    assert_eq!("progress_change", state.screen_state.last_action);
    assert_eq!("progress_changed", state.screen_state.last_event);
}

#[test]
fn clear_hover_closes_open_tooltip_when_pointer_leaves_window() {
    let mut state = window_state_for_selected_page("tooltip");
    state.screen_state.register_tooltip_hover_open();

    assert!(state.screen_state.is_tooltip_open());
    assert!(clear_hover(&mut state));

    assert!(!state.screen_state.is_tooltip_open());
    assert_eq!("tooltip_hover", state.screen_state.last_action);
    assert_eq!("tooltip_closed", state.screen_state.last_event);
    assert_eq!("hover=false focus=false", state.screen_state.state_label);
}

impl StorybookWindowInput for FakeRuntimeWindow {
    fn scroll_wheel(&self) -> Option<(f32, f32)> {
        None
    }

    fn mouse_position(&self) -> Option<(f32, f32)> {
        self.mouse_position
    }

    fn mouse_down(&self, button: MouseButton) -> bool {
        self.mouse_buttons.contains(&button)
    }

    fn surface_size(&self) -> (usize, usize) {
        self.size
    }
}

impl StorybookKeyboardInput for FakeRuntimeWindow {
    fn key_down(&self, key: Key) -> bool {
        self.keys_down.contains(&key)
    }

    fn keys_pressed(&self) -> Vec<Key> {
        self.keys_pressed.clone()
    }
}

impl StorybookCursorPort for FakeRuntimeWindow {
    fn set_fallback_cursor(&mut self, cursor: CursorStyle) {
        self.fallback_cursor = Some(cursor);
    }

    fn set_pointing_hand_cursor(&mut self) {
        self.pointing_hand += 1;
    }
}

impl MouseTraceWindow for FakeRuntimeWindow {
    fn mouse_pos(&self) -> Option<(f32, f32)> {
        self.mouse_position
    }

    fn size(&self) -> (usize, usize) {
        self.size
    }

    fn left_down(&self) -> bool {
        self.mouse_buttons.contains(&MouseButton::Left)
    }
}

#[test]
fn single_window_loop_stops_when_closed_and_propagates_update_errors() {
    let mut closed = FakeRuntimeWindow {
        size: (10, 10),
        ..FakeRuntimeWindow::default()
    };
    let mut renderer = StorybookFrameRenderer::new();
    super::super::run_single_window(
        &mut closed,
        &mut renderer,
        Canvas::new(10, 10, 0),
        0,
        StorybookWindowState::default(),
    )
    .kuc_expect("closed window is a clean stop");
    assert_eq!(0, closed.updates);

    let mut failing = FakeRuntimeWindow {
        open: true,
        size: (10, 10),
        fail_update: true,
        ..FakeRuntimeWindow::default()
    };
    assert_eq!(
        Err("frame update failed"),
        super::super::run_single_window(
            &mut failing,
            &mut renderer,
            Canvas::new(10, 10, 0),
            1,
            StorybookWindowState::default(),
        )
    );
}
