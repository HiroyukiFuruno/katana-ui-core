use super::*;

pub(super) fn assert_fail_closed_pointer_down(controller: &mut UiSurfaceGestureController) {
    let miss = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 1,
        position: UiSurfacePoint::new(0, 0),
    });
    assert_eq!(miss.target, None);
    assert!(!miss.captured);
    let no_pan = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 2,
        position: UiSurfacePoint::new(20, 30),
    });
    assert_eq!(no_pan.target, Some(UiStateId::new("surface")));
    assert!(!no_pan.captured);
}

#[test]
fn capture_keeps_active_pointer_when_new_pointer_down_arrives() {
    let capabilities = UiSurfaceGestureCapabilities::default().pointer_pan(true);
    let mut controller = UiSurfaceGestureController::new([surface(capabilities)]);
    let origin = UiSurfacePoint::new(20, 30);
    let secondary = UiSurfacePoint::new(30, 40);

    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 1,
        position: origin,
    });
    assert!(down.captured);

    let blocked = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 2,
        position: secondary,
    });
    assert!(!blocked.captured);
    assert!(blocked.event.is_none());

    let moved = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 1,
        position: UiSurfacePoint::new(25, 32),
    });
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 5.0,
            delta_y: 2.0
        })
    );

    let released = controller.apply(UiSurfaceGestureInput::PointerUp {
        pointer_id: 1,
        position: UiSurfacePoint::new(25, 32),
    });
    assert!(released.captured);
}

#[test]
fn ignored_down_does_not_create_capture_for_following_moves() {
    let capabilities = UiSurfaceGestureCapabilities::default().pointer_pan(true);
    let mut controller = UiSurfaceGestureController::new([surface(capabilities)]);
    let point = UiSurfacePoint::new(20, 30);
    let ignored_down = controller.apply_with_override(
        UiSurfaceGestureInput::PointerDown {
            pointer_id: 1,
            position: point,
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored_down.captured);
    assert!(ignored_down.event.is_some());

    let move_after_ignored_down = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 1,
        position: UiSurfacePoint::new(20, 10),
    });
    assert!(!move_after_ignored_down.captured);
    assert!(move_after_ignored_down.event.is_none());
}

pub(super) fn assert_zero_delta_move(controller: &mut UiSurfaceGestureController) {
    let moved = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 1,
        position: UiSurfacePoint::new(20, 30),
    });
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 0.0,
            delta_y: 0.0
        })
    );
}

#[test]
fn ignored_non_pointer_event_keeps_the_active_pointer_capture() {
    let capabilities = UiSurfaceGestureCapabilities::default()
        .pointer_pan(true)
        .zoom(true);
    let mut controller = UiSurfaceGestureController::new([surface(capabilities)]);
    let origin = UiSurfacePoint::new(20, 30);
    assert!(
        controller
            .apply(UiSurfaceGestureInput::PointerDown {
                pointer_id: 1,
                position: origin,
            })
            .captured
    );

    let ignored_zoom = controller.apply_with_override(
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.25,
            center: origin,
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored_zoom.captured);
    assert!(ignored_zoom.event.is_some());
    assert!(ignored_zoom.command.is_none());

    let moved = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 1,
        position: UiSurfacePoint::new(24, 33),
    });
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 4.0,
            delta_y: 3.0
        })
    );
}

#[test]
fn zoom_rejects_non_positive_and_non_finite_multipliers_and_fullscreen_requires_capability() {
    let mut controller = UiSurfaceGestureController::new([surface(
        UiSurfaceGestureCapabilities::default().zoom(true),
    )]);
    let center = UiSurfacePoint::new(20, 30);
    for multiplier in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let outcome = controller.apply(UiSurfaceGestureInput::Zoom { multiplier, center });
        assert_eq!(outcome.target, Some(UiStateId::new("surface")));
        assert!(!outcome.captured);
    }
    assert_eq!(
        controller.set_fullscreen(&UiStateId::new("surface"), true),
        None
    );
}
