use super::*;
use crate::visual::preview_detail;
use crate::visual::window_interaction::StorybookCursorStyle;
use minifb::{CursorStyle, MouseButton};

struct FakeHoverWindow {
    position: Option<(f32, f32)>,
    size: (usize, usize),
    cursor: Option<CursorStyle>,
    pointing_hand: usize,
}

impl StorybookWindowInput for FakeHoverWindow {
    fn scroll_wheel(&self) -> Option<(f32, f32)> {
        None
    }

    fn mouse_position(&self) -> Option<(f32, f32)> {
        self.position
    }

    fn mouse_down(&self, _button: MouseButton) -> bool {
        false
    }

    fn surface_size(&self) -> (usize, usize) {
        self.size
    }
}

impl StorybookCursorPort for FakeHoverWindow {
    fn set_fallback_cursor(&mut self, cursor: CursorStyle) {
        self.cursor = Some(cursor);
    }

    fn set_pointing_hand_cursor(&mut self) {
        self.pointing_hand += 1;
    }
}

#[test]
fn presentation_and_scale_resolution_are_headless_and_deterministic() {
    let window = FakeHoverWindow {
        position: None,
        size: (20, 10),
        cursor: None,
        pointing_hand: 0,
    };
    let frame = Canvas::new(40, 20, 0x112233);

    let presented = present_for_window(&window, &frame);

    assert_eq!((20, 10), (presented.width(), presented.height()));
    assert_eq!(None, StorybookWindowInput::scroll_wheel(&window));
    assert!(!StorybookWindowInput::mouse_down(
        &window,
        MouseButton::Left
    ));
    assert_eq!(2.0, resolve_storybook_scale_factor(Some("2"), 1.0));
    assert_eq!(1.5, resolve_storybook_scale_factor(Some("invalid"), 1.5));
    assert_eq!(1.5, resolve_storybook_scale_factor(None, 1.5));
    assert_ne!(selection_color("light"), selection_color("dark"));
}

#[test]
fn hover_port_clears_missing_pointer_and_maps_component_pointer() {
    let mut state = StorybookWindowState {
        selected_page: "button",
        ..StorybookWindowState::default()
    };
    state.screen_state.set_preview_hovered(true);
    let mut missing = FakeHoverWindow {
        position: None,
        size: (render::WIDTH, render::HEIGHT),
        cursor: None,
        pointing_hand: 0,
    };
    assert!(apply_hover(&mut missing, &mut state));

    let target = preview_detail::component_action_hit_rect("button");
    let mut present = FakeHoverWindow {
        position: Some(((target.x + 4) as f32, (target.y + 4) as f32)),
        size: (render::WIDTH, render::HEIGHT),
        cursor: None,
        pointing_hand: 0,
    };
    assert!(apply_hover(&mut present, &mut state));
    assert!(matches!(
        present.cursor,
        Some(CursorStyle::Arrow | CursorStyle::OpenHand)
    ));
    assert_eq!(
        usize::from(
            super::super::window_interaction::cursor_style_at(&state, target.x + 4, target.y + 4)
                == StorybookCursorStyle::PointingHand
        ),
        present.pointing_hand
    );

    state.screen_state.set_preview_hovered(true);
    let mut outside = FakeHoverWindow {
        position: Some((-1.0, -1.0)),
        size: (render::WIDTH, render::HEIGHT),
        cursor: None,
        pointing_hand: 0,
    };
    assert!(apply_hover(&mut outside, &mut state));
}
