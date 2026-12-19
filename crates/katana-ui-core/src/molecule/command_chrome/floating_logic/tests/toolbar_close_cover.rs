use super::*;

#[test]
fn close_reason_mapping_and_default_priority_cover_every_variant() {
    assert_eq!(
        dropdown_close_reason(FloatingCommandToolbarCloseReason::OutsideClick),
        CommandChromeDropdownCloseReason::OutsideClick
    );
    assert_eq!(
        dropdown_close_reason(FloatingCommandToolbarCloseReason::Escape),
        CommandChromeDropdownCloseReason::Escape
    );
    assert_eq!(
        dropdown_close_reason(FloatingCommandToolbarCloseReason::ConsumerSurfaceClick),
        CommandChromeDropdownCloseReason::Explicit
    );
    assert_eq!(
        dropdown_close_reason(FloatingCommandToolbarCloseReason::Explicit),
        CommandChromeDropdownCloseReason::Explicit
    );
    assert_eq!(
        placement_priority(&[]),
        vec![Placement::BottomStart, Placement::TopStart]
    );
    assert_eq!(
        placement_priority(&[Placement::Right]),
        vec![Placement::Right]
    );
}

#[test]
fn synchronize_toolbar_and_visibility_paths_cover_expected_state_transitions() {
    let mut floating = floating();
    let anchor = crate::interaction::placement::Rect::new(0, 0, 12, 6);
    let viewport = crate::interaction::placement::Rect::new(0, 0, 120, 120);
    let toolbar_presentation = toolbar_presentation();
    let presentation = FloatingCommandToolbarPresentation::new(
        anchor,
        viewport,
        FloatingCommandToolbarVisibility::Visible,
    );

    assert!(floating.synchronize_toolbar_presentation(toolbar_presentation.clone()));
    assert!(!floating.synchronize_toolbar_presentation(toolbar_presentation));
    assert!(floating.synchronize_presentation(presentation));
    assert!(floating.is_open());
    assert!(floating.placement_model().is_some());

    assert_close_and_reopen(&mut floating, anchor, viewport, presentation);
    let previous_placement = floating.placement_model();
    assert!(floating.synchronize_measured_panel(Size::new(41, 21)));
    let measured_placement = floating.placement_model();
    assert_eq!(previous_placement, measured_placement);

    let unchanged = floating.synchronize_measured_panel(Size::new(41, 21));
    assert!(!unchanged);

    let close_event = floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::Escape,
    });
    assert!(matches!(
        close_event.first(),
        Some(FloatingCommandToolbarEvent::Closed {
            reason: FloatingCommandToolbarCloseReason::Escape
        })
    ));

    let closed = floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::OutsideClick,
    });
    assert!(closed.is_empty());
}

pub(super) fn assert_close_and_reopen(
    floating: &mut FloatingCommandToolbar,
    anchor: crate::interaction::placement::Rect,
    viewport: crate::interaction::placement::Rect,
    visible: FloatingCommandToolbarPresentation,
) {
    assert!(!floating.synchronize_presentation(visible));
    let closed = FloatingCommandToolbarPresentation::new(
        anchor,
        viewport,
        FloatingCommandToolbarVisibility::Closed,
    );
    assert!(floating.synchronize_presentation(closed));
    assert!(!floating.is_open());
    assert!(floating.placement_model().is_none());
    assert!(floating.bounds_model().is_none());
    let reopen = FloatingCommandToolbarPresentation::new(
        anchor,
        viewport,
        FloatingCommandToolbarVisibility::Visible,
    );
    assert!(floating.synchronize_presentation(reopen));
}

pub(super) fn toolbar_presentation() -> super::super::super::CommandChromeToolbarPresentation {
    super::super::super::CommandChromeToolbarPresentation {
        actions: vec![CommandChromeAction::new("copy", "Copy")],
        groups: Vec::new(),
        display_mode: crate::molecule::command_chrome::CommandChromeDisplayMode::LabelOnly,
        density: crate::molecule::toolbar::ToolbarDensity::default(),
        overflow_strategy: crate::molecule::toolbar::ToolbarStrategy::default(),
    }
}

#[test]
fn dismiss_with_consumer_surface_click_drops_down_to_toolbar_close_reason() {
    let mut floating = floating();
    floating.initialize_visible();
    floating.toolbar.open_dropdown = Some(CommandChromeOpenDropdown::new(
        "format".into(),
        CommandChromeDropdownLayout::new(
            crate::interaction::placement::Rect::new(0, 0, 10, 10),
            crate::interaction::placement::Rect::new(0, 0, 100, 100),
            crate::interaction::placement::Size::new(50, 40),
        ),
        Some(0),
    ));

    let events = floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::ConsumerSurfaceClick,
    });

    assert!(matches!(
        events.first(),
        Some(FloatingCommandToolbarEvent::FocusRetained)
    ));
    assert!(events.iter().any(|event| {
        matches!(
            event,
            FloatingCommandToolbarEvent::Toolbar {
                event: CommandChromeToolbarEvent::DropdownClosed {
                    reason: CommandChromeDropdownCloseReason::Explicit,
                    ..
                }
            }
        )
    }));
}

#[test]
fn synchronize_toolbar_rejects_noop_presentation_updates_without_state_change() {
    let mut floating = floating();
    let same = FloatingCommandToolbarPresentation::new(
        crate::interaction::placement::Rect::new(0, 0, 12, 6),
        crate::interaction::placement::Rect::new(0, 0, 120, 120),
        FloatingCommandToolbarVisibility::Closed,
    );
    assert!(floating.synchronize_presentation(same));
    assert!(!floating.synchronize_presentation(same));
}
