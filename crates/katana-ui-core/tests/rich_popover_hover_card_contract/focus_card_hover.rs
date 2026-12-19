use super::*;

#[test]
fn hover_card_pointer_and_focus_keep_card_open() {
    let mut hover_card = HoverCard::new("Capability")
        .open_delay_ms(0)
        .close_delay_ms(CLOSE_DELAY_MS)
        .pointer_follow(true)
        .slot_action(PopoverActionSlot::new("configure-action", "Configure"));

    assert_eq!(
        HoverCardEvent::Opened,
        hover_card.apply_hover_card_action(HoverCardAction::AnchorPointerEntered)
    );
    assert_eq!(
        HoverCardEvent::CloseScheduled,
        hover_card.apply_hover_card_action(HoverCardAction::AnchorPointerLeft)
    );
    assert_eq!(
        HoverCardEvent::KeptOpen,
        hover_card.apply_hover_card_action(HoverCardAction::CardPointerEntered)
    );
    assert_eq!(
        HoverCardEvent::KeptOpen,
        hover_card.apply_hover_card_action(HoverCardAction::TimerElapsed(CLOSE_DELAY_MS))
    );
    assert_eq!(HoverCardDelayState::PausedClose, hover_card.delay_state());

    let focused = hover_card.apply_hover_card_action(HoverCardAction::InnerFocusEntered(
        UiNodeId::new("configure-action"),
    ));

    assert_eq!(HoverCardEvent::KeptOpen, focused);
    assert!(hover_card.is_open());
    assert!(hover_card.pointer_follow_model());
}

#[test]
fn hover_card_covers_pointer_focus_leave_and_idle_timer_paths() {
    let point = Point::new(12, 24);
    let mut static_card = HoverCard::new("Static");
    assert_eq!(
        HoverCardEvent::Ignored,
        static_card.apply_hover_card_action(HoverCardAction::PointerMoved(point))
    );
    assert_eq!(
        HoverCardEvent::DelayPending,
        static_card.apply_hover_card_action(HoverCardAction::TimerElapsed(1))
    );

    let mut following = HoverCard::new("Following")
        .pointer_follow(true)
        .close_delay_ms(CLOSE_DELAY_MS);
    assert_eq!(
        HoverCardEvent::PointerAnchorUpdated,
        following.apply_hover_card_action(HoverCardAction::PointerMoved(point))
    );
    for action in [
        HoverCardAction::CardPointerLeft,
        HoverCardAction::AnchorBlurred,
        HoverCardAction::InnerFocusLeft(UiNodeId::new("inner")),
    ] {
        assert_eq!(
            HoverCardEvent::CloseScheduled,
            following.apply_hover_card_action(action)
        );
    }
    assert_eq!(
        HoverCardEvent::Opened,
        following.apply_hover_card_action(HoverCardAction::AnchorFocused)
    );
}

#[test]
fn popover_focus_arrow_slots_and_keep_open_are_contract_options() {
    let anchor = UiNodeId::new("toolbar-anchor");
    let first_action = PopoverActionSlot::new("copy-action", "Copy");
    let slots = PopoverSlots::new()
        .heading("Quick actions")
        .body("Operate on the current selection")
        .action(first_action.clone());
    let mut popover = Popover::new("Actions")
        .open(true)
        .arrow(PopoverArrowSpec::new(true, 10, "surface-raised"))
        .slots(slots)
        .focus_management(PopoverFocusManagement::FirstInteractive)
        .focus_return_target(anchor.clone())
        .keep_open_on_inner_focus(true)
        .auto_flip_priority([Placement::BottomStart, Placement::TopStart]);

    let focus = popover.apply_action(&UiAction::focus(popover.state_id().clone()));
    let dismiss = popover.apply_action(&UiAction::dismiss(popover.state_id().clone()));

    assert_eq!(Some(first_action.node_id), popover.open_focus_target());
    assert_eq!(Some(anchor), popover.close_focus_target());
    assert!(popover.arrow_model().visible);
    assert_eq!(10, popover.arrow_model().size_px);
    assert_eq!("surface-raised", popover.arrow_model().tone);
    assert_eq!("Quick actions", popover.slots_model().heading);
    assert_eq!(2, popover.auto_flip_priority_model().len());
    assert!(focus.handled);
    assert!(dismiss.handled);
    assert!(dismiss.after.open);
}
