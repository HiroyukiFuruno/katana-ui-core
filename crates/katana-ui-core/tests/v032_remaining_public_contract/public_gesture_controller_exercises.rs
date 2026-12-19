use super::*;

#[test]
fn public_gesture_controller_exercises_every_input_and_override_route() {
    let pan_target = UiStateId::new("pan");
    let rich_target = UiStateId::new("rich");
    let pan = UiGestureSurface::new(pan_target.clone(), UiRect::new(0, 0, 20, 20))
        .capabilities(UiSurfaceGestureCapabilities::default().pointer_pan(true));
    let rich = UiGestureSurface::new(rich_target.clone(), UiRect::new(30, 0, 20, 20)).capabilities(
        UiSurfaceGestureCapabilities::default()
            .smooth_scroll_pan(true)
            .zoom(true)
            .fullscreen(true),
    );
    let passive = UiGestureSurface::new("passive", UiRect::new(60, 0, 20, 20));
    let mut controller = UiSurfaceGestureController::new(vec![pan, rich, passive]);

    let callback_called = Cell::new(false);
    let miss = controller.apply_with_override(
        UiSurfaceGestureInput::PointerDown {
            pointer_id: 1,
            position: UiSurfacePoint::new(100, 100),
        },
        |_| {
            callback_called.set(true);
            UiSurfaceGestureOverride::Ignore
        },
    );
    assert!(!miss.captured);
    assert!(!callback_called.get());

    let passive_down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 2,
        position: UiSurfacePoint::new(65, 5),
    });
    assert_eq!(passive_down.target, Some(UiStateId::new("passive")));
    assert!(!passive_down.captured);

    assert!(
        controller
            .apply(UiSurfaceGestureInput::PointerDown {
                pointer_id: 3,
                position: UiSurfacePoint::new(5, 5),
            })
            .captured
    );
    assert!(
        !controller
            .apply(UiSurfaceGestureInput::PointerMove {
                pointer_id: 4,
                position: UiSurfacePoint::new(6, 6),
            })
            .captured
    );
    let moved = controller.apply_with_override(
        UiSurfaceGestureInput::PointerMove {
            pointer_id: 3,
            position: UiSurfacePoint::new(8, 9),
        },
        |_| UiSurfaceGestureOverride::UseDefault,
    );
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 3.0,
            delta_y: 4.0,
        })
    );
    assert!(
        controller
            .apply(UiSurfaceGestureInput::PointerUp {
                pointer_id: 3,
                position: UiSurfacePoint::new(8, 9),
            })
            .captured
    );
    assert!(
        !controller
            .apply(UiSurfaceGestureInput::PointerUp {
                pointer_id: 3,
                position: UiSurfacePoint::new(8, 9),
            })
            .captured
    );

    let scrolled = controller.apply(UiSurfaceGestureInput::SmoothScroll {
        position: UiSurfacePoint::new(35, 5),
        delta_x: 2.0,
        delta_y: -3.0,
    });
    assert_eq!(
        scrolled.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 2.0,
            delta_y: -3.0,
        })
    );
    assert!(
        !controller
            .apply(UiSurfaceGestureInput::SmoothScroll {
                position: UiSurfacePoint::new(65, 5),
                delta_x: 1.0,
                delta_y: 1.0,
            })
            .captured
    );

    let zoomed = controller.apply_with_override(
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.5,
            center: UiSurfacePoint::new(35, 5),
        },
        |_| {
            UiSurfaceGestureOverride::Command(UiSurfaceGestureCommand::ZoomBy {
                multiplier: 2.0,
                center: UiSurfacePoint::new(35, 5),
            })
        },
    );
    assert_eq!(
        zoomed.command,
        Some(UiSurfaceGestureCommand::ZoomBy {
            multiplier: 2.0,
            center: UiSurfacePoint::new(35, 5),
        })
    );
    let ignored = controller.apply_with_override(
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.25,
            center: UiSurfacePoint::new(35, 5),
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored.captured);
    assert!(ignored.command.is_none());
    for multiplier in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(
            !controller
                .apply(UiSurfaceGestureInput::Zoom {
                    multiplier,
                    center: UiSurfacePoint::new(35, 5),
                })
                .captured
        );
    }

    assert!(controller.set_fullscreen(&rich_target, true).is_some());
    assert_eq!(controller.set_fullscreen(&pan_target, true), None);
    assert_eq!(
        controller.set_fullscreen(&UiStateId::new("missing"), true),
        None
    );
}
