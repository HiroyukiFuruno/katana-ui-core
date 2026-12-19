use super::*;

pub(super) fn floating() -> FloatingCommandToolbar {
    FloatingCommandToolbar::new(
        super::super::super::CommandChromeToolbar::new(),
        FloatingCommandToolbarLayout::new(
            Rect::new(10, 10, 4, 4),
            Size::new(40, 20),
            Rect::new(0, 0, 100, 100),
        ),
    )
}

#[test]
fn closed_toolbar_actions_are_ignored_and_dismiss_closes_an_open_dropdown_first() {
    let mut floating = floating();
    assert!(
        floating
            .apply_action(FloatingCommandToolbarAction::Toolbar {
                action: CommandChromeToolbarAction::DismissDropdown {
                    reason: CommandChromeDropdownCloseReason::Explicit,
                },
            })
            .is_empty()
    );

    floating.initialize_visible();
    floating.focus_return_target = Some(crate::render_model::UiNodeId::new("surface"));
    floating.toolbar.open_dropdown = Some(CommandChromeOpenDropdown::new(
        "menu".into(),
        CommandChromeDropdownLayout::new(
            Rect::new(0, 0, 10, 10),
            Rect::new(0, 0, 100, 100),
            Size::new(50, 40),
        ),
        None,
    ));
    let events = floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::OutsideClick,
    });
    assert!(matches!(
        events.first(),
        Some(FloatingCommandToolbarEvent::FocusRetained)
    ));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, FloatingCommandToolbarEvent::Toolbar { .. }))
    );
    assert!(matches!(
        events.last(),
        Some(FloatingCommandToolbarEvent::FocusReturnRequested { target })
            if target.as_str() == "surface"
    ));
    assert!(events.iter().any(|event| matches!(
        event,
        FloatingCommandToolbarEvent::Closed {
            reason: FloatingCommandToolbarCloseReason::OutsideClick
        }
    )));
}

#[test]
fn apply_action_dispatches_toolbar_events_with_open_reposition_and_toolbar_routes() {
    let mut floating = floating();
    assert_open_reposition_and_resize(&mut floating);
    let mut toolbar_floating = dropdown_toolbar_floating();
    let toolbar_activation = toolbar_floating.apply_action(FloatingCommandToolbarAction::Toolbar {
        action: CommandChromeToolbarAction::Activate {
            action_id: "format".into(),
        },
    });
    assert!(matches!(
        toolbar_activation.get(1),
        Some(FloatingCommandToolbarEvent::Toolbar {
            event: CommandChromeToolbarEvent::DropdownOpened { .. }
        })
    ));
    assert_dropdown_lifecycle(&mut toolbar_floating);
    assert_unknown_toolbar_action_and_close(&mut floating);
}

pub(super) fn assert_open_reposition_and_resize(floating: &mut FloatingCommandToolbar) {
    let open_event = floating.apply_action(FloatingCommandToolbarAction::Open);
    assert!(matches!(
        open_event.first(),
        Some(FloatingCommandToolbarEvent::Opened { .. })
    ));
    let reposition_event = floating.apply_action(FloatingCommandToolbarAction::Open);
    assert!(matches!(
        reposition_event.first(),
        Some(FloatingCommandToolbarEvent::Repositioned { .. })
    ));

    let resized = floating.apply_action(FloatingCommandToolbarAction::UpdateLayout {
        layout: FloatingCommandToolbarLayout::new(
            crate::interaction::placement::Rect::new(10, 10, 20, 10),
            Size::new(80, 20),
            crate::interaction::placement::Rect::new(0, 0, 120, 120),
        ),
    });
    assert!(matches!(
        resized.first(),
        Some(FloatingCommandToolbarEvent::Repositioned { .. })
    ));
}

pub(super) fn dropdown_toolbar_floating() -> FloatingCommandToolbar {
    let mut toolbar_floating = FloatingCommandToolbar::new(
        super::super::super::CommandChromeToolbar::new().action(
            CommandChromeAction::new("format", "Format").dropdown(
                CommandChromeDropdown::new(CommandChromeDropdownTrigger::Primary)
                    .item(CommandChromeDropdownItem::new("item", "Item")),
            ),
        ),
        FloatingCommandToolbarLayout::new(
            crate::interaction::placement::Rect::new(10, 10, 4, 4),
            Size::new(40, 20),
            crate::interaction::placement::Rect::new(0, 0, 120, 120),
        ),
    );
    toolbar_floating.toolbar_model_mut().update_dropdown_layout(
        "format".into(),
        CommandChromeDropdownLayout::new(
            crate::interaction::placement::Rect::new(0, 0, 10, 10),
            crate::interaction::placement::Rect::new(0, 0, 120, 120),
            Size::new(40, 20),
        ),
    );
    toolbar_floating.initialize_visible();
    toolbar_floating
}

pub(super) fn assert_unknown_toolbar_action_and_close(floating: &mut FloatingCommandToolbar) {
    let events = floating.apply_action(FloatingCommandToolbarAction::Toolbar {
        action: CommandChromeToolbarAction::Activate {
            action_id: "format".into(),
        },
    });
    assert!(events.is_empty());

    let closed = floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::Explicit,
    });
    assert!(matches!(
        closed.first(),
        Some(FloatingCommandToolbarEvent::Closed { .. })
    ));
    assert!(
        floating
            .apply_action(FloatingCommandToolbarAction::Dismiss {
                reason: FloatingCommandToolbarCloseReason::Explicit,
            })
            .is_empty()
    );
}
