use super::*;

#[test]
fn consumer_can_plan_command_chrome_overflow_with_owned_action_identity() {
    let toolbar = CommandChromeToolbar::new()
        .overflow_strategy(ToolbarStrategy::Menu)
        .action(CommandChromeAction::new("primary", "Primary").priority(ToolbarPriority::new(100)))
        .action(
            CommandChromeAction::new("secondary", "Secondary").priority(ToolbarPriority::new(10)),
        );
    let owned_identity = String::from("primary");
    let plan = toolbar.plan_overflow(
        50,
        10,
        &[
            CommandChromeMeasuredAction::new(owned_identity, 40),
            CommandChromeMeasuredAction::new(String::from("secondary"), 40),
        ],
    );

    assert_eq!(plan.visible_action_ids(), vec!["primary"]);
    assert_eq!(plan.hidden_action_ids(), vec!["secondary"]);
    assert!(plan.overflow_trigger_visible());
}

#[test]
fn public_typed_gesture_contract_needs_no_consumer_string_or_geometry_parsing() {
    let target = UiStateId::new("opaque-surface");
    let capabilities = UiSurfaceGestureCapabilities::default()
        .pointer_pan(true)
        .smooth_scroll_pan(true)
        .zoom(true)
        .fullscreen(true);
    let mut controller = UiSurfaceGestureController::new([UiGestureSurface::new(
        target.clone(),
        UiRect::new(10, 20, 100, 80),
    )
    .capabilities(capabilities)]);

    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 7,
        position: UiSurfacePoint::new(30, 40),
    });
    assert!(down.captured);
    assert_eq!(down.target.as_ref(), Some(&target));

    let moved = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 7,
        position: UiSurfacePoint::new(34, 47),
    });
    assert_eq!(
        moved.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 4.0,
            delta_y: 7.0,
        })
    );

    let zoomed = controller.apply_with_override(
        UiSurfaceGestureInput::Zoom {
            multiplier: 1.25,
            center: UiSurfacePoint::new(34, 47),
        },
        |event| match event.input {
            UiSurfaceGestureInput::Zoom { center, .. } => {
                UiSurfaceGestureOverride::Command(UiSurfaceGestureCommand::ZoomBy {
                    multiplier: 2.0,
                    center,
                })
            }
            _ => UiSurfaceGestureOverride::UseDefault,
        },
    );
    assert!(zoomed.captured);
    assert_eq!(
        zoomed.command,
        Some(UiSurfaceGestureCommand::ZoomBy {
            multiplier: 2.0,
            center: UiSurfacePoint::new(34, 47),
        })
    );
    assert_eq!(
        controller.set_fullscreen(&target, true),
        Some(UiSurfaceHostEvent::FullscreenChanged {
            target,
            fullscreen: true,
        })
    );
}

#[test]
fn public_gesture_contract_tracks_unhandled_and_default_override_paths() {
    let capabilities = UiSurfaceGestureCapabilities::default().pointer_pan(true);
    let mut controller = UiSurfaceGestureController::new([
        UiGestureSurface::new("no-pan", UiRect::new(0, 0, 10, 10)),
        UiGestureSurface::new("pan", UiRect::new(20, 20, 20, 20)).capabilities(capabilities),
    ]);

    let miss = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 1,
        position: UiSurfacePoint::new(40, 40),
    });
    assert!(miss.target.is_none());
    assert!(!miss.captured);

    let down = controller.apply(UiSurfaceGestureInput::PointerDown {
        pointer_id: 2,
        position: UiSurfacePoint::new(25, 25),
    });
    assert_eq!(down.target.as_ref(), Some(&UiStateId::new("pan")));
    assert!(down.captured);

    let stale_move = controller.apply(UiSurfaceGestureInput::PointerMove {
        pointer_id: 3,
        position: UiSurfacePoint::new(25, 25),
    });
    assert_eq!(stale_move.target.as_ref(), Some(&UiStateId::new("pan")));
    assert!(!stale_move.captured);

    let ignored = controller.apply_with_override(
        UiSurfaceGestureInput::PointerMove {
            pointer_id: 2,
            position: UiSurfacePoint::new(30, 32),
        },
        |_| UiSurfaceGestureOverride::UseDefault,
    );
    assert_eq!(
        ignored.command,
        Some(UiSurfaceGestureCommand::PanBy {
            delta_x: 5.0,
            delta_y: 7.0,
        })
    );
    assert!(ignored.captured);

    let stale_up = controller.apply(UiSurfaceGestureInput::PointerUp {
        pointer_id: 3,
        position: UiSurfacePoint::new(30, 32),
    });
    assert_eq!(stale_up.target.as_ref(), Some(&UiStateId::new("pan")));
    assert!(!stale_up.captured);
}
