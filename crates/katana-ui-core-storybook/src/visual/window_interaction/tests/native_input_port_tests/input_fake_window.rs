use super::*;

impl Default for FakeWindowInput {
    fn default() -> Self {
        Self {
            scroll: None,
            mouse: Some((10.0, 10.0)),
            left_down: false,
            right_down: false,
            size: SURFACE_SIZE,
        }
    }
}

impl StorybookWindowInput for FakeWindowInput {
    fn scroll_wheel(&self) -> Option<(f32, f32)> {
        self.scroll
    }

    fn mouse_position(&self) -> Option<(f32, f32)> {
        self.mouse
    }

    fn mouse_down(&self, button: MouseButton) -> bool {
        match button {
            MouseButton::Left => self.left_down,
            MouseButton::Right => self.right_down,
            MouseButton::Middle => false,
            MouseButton::Back | MouseButton::Forward => false,
        }
    }

    fn surface_size(&self) -> (usize, usize) {
        self.size
    }
}

#[test]
fn scroll_input_port_covers_absent_zero_pointerless_invalid_and_valid_input() {
    let mut state = StorybookWindowState::default();
    assert!(!apply_scroll(&FakeWindowInput::default(), &mut state));
    assert!(!apply_scroll(
        &FakeWindowInput {
            scroll: Some((0.0, 0.0)),
            ..FakeWindowInput::default()
        },
        &mut state,
    ));
    let _ = apply_scroll(
        &FakeWindowInput {
            scroll: Some((0.0, -1.0)),
            mouse: None,
            ..FakeWindowInput::default()
        },
        &mut state,
    );
    assert!(!apply_scroll(
        &FakeWindowInput {
            scroll: Some((1.0, -1.0)),
            mouse: Some((-1.0, -1.0)),
            ..FakeWindowInput::default()
        },
        &mut state,
    ));
    let _ = apply_scroll(
        &FakeWindowInput {
            scroll: Some((1.0, -1.0)),
            ..FakeWindowInput::default()
        },
        &mut state,
    );
}

#[test]
fn mouse_input_port_covers_missing_invalid_idle_and_release_paths() {
    let frame = Canvas::new(SURFACE_SIZE.0, SURFACE_SIZE.1, 0);
    let mut left_was_down = false;
    let mut right_was_down = false;
    let mut state = StorybookWindowState::default();
    assert!(!apply_mouse_click(
        &FakeWindowInput {
            mouse: None,
            ..FakeWindowInput::default()
        },
        &mut state,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));
    assert!(!apply_mouse_click(
        &FakeWindowInput {
            mouse: Some((-1.0, -1.0)),
            ..FakeWindowInput::default()
        },
        &mut state,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));
    assert!(!apply_mouse_click(
        &FakeWindowInput::default(),
        &mut state,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));

    state.tabs_drag_target = Some(TabsDragTarget {
        tab_id: "tab-a".to_string(),
        committed: false,
    });
    assert!(apply_mouse_click(
        &FakeWindowInput::default(),
        &mut state,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));

    state.screen_state.button_pressed = true;
    assert!(apply_mouse_click(
        &FakeWindowInput::default(),
        &mut state,
        &frame,
        &mut left_was_down,
        &mut right_was_down,
    ));
}

pub(super) fn held_at(x: usize, y: usize) -> FakeWindowInput {
    FakeWindowInput {
        mouse: Some((x as f32, y as f32)),
        left_down: true,
        ..FakeWindowInput::default()
    }
}

pub(super) fn press(
    window: &FakeWindowInput,
    state: &mut StorybookWindowState,
    frame: &Canvas,
) -> bool {
    let mut left_was_down = false;
    let mut right_was_down = false;
    apply_mouse_click(
        window,
        state,
        frame,
        &mut left_was_down,
        &mut right_was_down,
    )
}
