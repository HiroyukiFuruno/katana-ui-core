use super::*;

#[test]
fn ignored_move_and_up_keep_internal_gesture_state() {
    let mut controller = UiSurfaceGestureController::new([surface(
        UiSurfaceGestureCapabilities::default().pointer_pan(true),
    )]);
    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 1,
        position: UiSurfacePoint::new(20, 30),
    });
    assert!(down.captured);

    let ignored_move = controller.apply_with_override(
        UiSurfaceGestureInput::PointerMove {
            pointer_id: 1,
            position: UiSurfacePoint::new(15, 30),
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored_move.captured);

    assert_zero_delta_move(&mut controller);

    let ignored_up = controller.apply_with_override(
        UiSurfaceGestureInput::PointerUp {
            pointer_id: 1,
            position: UiSurfacePoint::new(20, 30),
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored_up.captured);

    let kept_after_ignored_up = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 1,
        position: UiSurfacePoint::new(40, 30),
    });
    assert_eq!(
        kept_after_ignored_up.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 20.0,
            delta_y: 0.0
        })
    );
}

#[path = "tests/down_pointer_capture.rs"]
mod down_pointer_capture;
use down_pointer_capture::{assert_fail_closed_pointer_down, assert_zero_delta_move};

#[path = "tests/surface_pointer_closed.rs"]
mod surface_pointer_closed;
use surface_pointer_closed::surface;
