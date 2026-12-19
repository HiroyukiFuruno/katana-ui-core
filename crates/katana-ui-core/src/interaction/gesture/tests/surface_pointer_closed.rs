use super::*;

pub(super) fn surface(capabilities: UiSurfaceGestureCapabilities) -> UiGestureSurface {
    UiGestureSurface::new("surface", UiRect::new(10, 20, 100, 80)).capabilities(capabilities)
}

#[test]
fn pointer_hover_and_drag_resolve_the_same_topmost_hit_surface() {
    let capabilities = UiSurfaceGestureCapabilities::default().pointer_pan(true);
    let mut controller = UiSurfaceGestureController::new([
        surface(capabilities),
        UiGestureSurface::new("top", UiRect::new(40, 40, 20, 20)).capabilities(capabilities),
    ]);
    let point = UiSurfacePoint::new(45, 45);
    assert_eq!(
        controller.hit_target(point).map(|hit| hit.target.as_str()),
        Some("top")
    );
    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 7,
        position: point,
    });
    assert_eq!(down.target, Some(UiStateId::new("top")));
    let moved = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 7,
        position: UiSurfacePoint::new(50, 48),
    });
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 5.0,
            delta_y: 3.0
        })
    );
    assert!(
        controller
            .apply(UiSurfaceGestureInput::PointerUp {
                pointer_id: 7,
                position: point
            })
            .captured
    );
}

#[test]
fn undeclared_capabilities_leave_scroll_and_zoom_uncaptured() {
    let mut controller = UiSurfaceGestureController::new([surface(Default::default())]);
    let point = UiSurfacePoint::new(20, 30);
    for input in [
        UiSurfaceGestureInput::SmoothScroll {
            position: point,
            delta_x: 1.0,
            delta_y: 2.0,
        },
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.2,
            center: point,
        },
    ] {
        let outcome = controller.apply(input);
        assert_eq!(outcome.target, Some(UiStateId::new("surface")));
        assert!(!outcome.captured);
        assert!(outcome.event.is_none());
    }
}

#[test]
fn typed_override_and_fullscreen_host_event_are_closed_contracts() {
    let capabilities = UiSurfaceGestureCapabilities::default()
        .zoom(true)
        .fullscreen(true);
    let mut controller = UiSurfaceGestureController::new([surface(capabilities)]);
    let center = UiSurfacePoint::new(20, 30);
    let outcome = controller.apply_with_override(
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.5,
            center,
        },
        |_| {
            UiSurfaceGestureOverride::Command(UiSurfaceGestureCommand::ZoomBy {
                multiplier: 2.0,
                center,
            })
        },
    );
    assert_eq!(
        outcome.command,
        Some(UiSurfaceGestureCommand::ZoomBy {
            multiplier: 2.0,
            center
        })
    );
    assert_eq!(
        controller.set_fullscreen(&UiStateId::new("surface"), true),
        Some(UiSurfaceHostEvent::FullscreenChanged {
            target: UiStateId::new("surface"),
            fullscreen: true
        })
    );
}

#[test]
fn pointer_and_override_fail_closed_for_misses_mismatches_and_non_pan_surfaces() {
    let mut controller = UiSurfaceGestureController::new([
        surface(UiSurfaceGestureCapabilities::default()),
        UiGestureSurface::new("pan", UiRect::new(30, 30, 10, 10))
            .capabilities(UiSurfaceGestureCapabilities::default().pointer_pan(true)),
    ]);
    assert_fail_closed_pointer_down(&mut controller);

    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 3,
        position: UiSurfacePoint::new(35, 35),
    });
    assert!(down.captured);
    let mismatch = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 4,
        position: UiSurfacePoint::new(36, 36),
    });
    assert!(!mismatch.captured);
    let ignored = controller.apply_with_override(
        UiSurfaceGestureInput::PointerMove {
            pointer_id: 3,
            position: UiSurfacePoint::new(38, 37),
        },
        |_| UiSurfaceGestureOverride::Ignore,
    );
    assert!(!ignored.captured);
    assert!(ignored.event.is_some());
    let stale_up = controller.apply(UiSurfaceGestureInput::PointerUp {
        pointer_id: 4,
        position: UiSurfacePoint::new(38, 37),
    });
    assert!(!stale_up.captured);
    let continued = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 3,
        position: UiSurfacePoint::new(39, 38),
    });
    assert_eq!(
        continued.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 4.0,
            delta_y: 3.0
        })
    );
    let released = controller.apply(UiSurfaceGestureInput::PointerUp {
        pointer_id: 3,
        position: UiSurfacePoint::new(39, 38),
    });
    assert!(released.captured);
}
