use super::*;

#[test]
fn placement_consumers_share_default_priority_contract() {
    let viewport = Rect::new(0, 0, 320, 220);
    let request = PlacementRequest::new(
        AnchorKind::virtual_rect(Rect::new(120, 190, 40, 24)),
        Placement::BottomStart,
        Size::new(120, 80),
        viewport,
    )
    .offset(4)
    .clamp_margin(8);
    let top_consumers = [PlacementConsumer::Tooltip, PlacementConsumer::HoverCard];
    let panel_consumers = [
        PlacementConsumer::Popover,
        PlacementConsumer::ContextMenu,
        PlacementConsumer::Menu,
        PlacementConsumer::MenuButton,
        PlacementConsumer::SelectBox,
        PlacementConsumer::ComboBox,
    ];

    for consumer in top_consumers {
        let result = PlacementEngine::resolve_for(consumer, &request);
        assert_eq!(Placement::Top, result.placement_used);
        assert!(viewport.contains_panel(result.position, Size::new(120, 80)));
    }

    for consumer in panel_consumers {
        let result = PlacementEngine::resolve_for(consumer, &request);
        assert_eq!(Placement::TopStart, result.placement_used);
        assert!(viewport.contains_panel(result.position, Size::new(120, 80)));
    }
}

#[test]
fn tooltip_delegates_non_tooltip_press_to_generic_state_handling() {
    let mut tooltip = Tooltip::new("Tooltip");
    let result = tooltip.apply_action(&UiAction::popover_toggle(tooltip.state_id().clone()));

    assert!(result.handled);
}

#[test]
fn context_menu_resolver_uses_shared_placement_engine_defaults() {
    let result = ContextMenuPlacementResolver::resolve(
        &ContextMenuAnchor::VirtualRect(katana_ui_core::molecule::ContextMenuRect::new(
            120, 190, 40, 24,
        )),
        ContextMenuSize::new(120, 80),
        ContextMenuViewport::new(320, 220),
        &[],
    );

    assert_eq!(ContextMenuPlacement::AboveStart, result.placement);
    assert_eq!(120, result.x);
    assert_eq!(110, result.y);
}

#[test]
fn hover_card_open_and_close_delays_are_state_transitions() {
    let mut hover_card = HoverCard::new("Diagnostics")
        .open_delay_ms(OPEN_DELAY_MS)
        .close_delay_ms(CLOSE_DELAY_MS);

    let scheduled = hover_card.apply_hover_card_action(HoverCardAction::AnchorPointerEntered);
    let early =
        hover_card.apply_hover_card_action(HoverCardAction::TimerElapsed(OPEN_DELAY_MS - 1));
    let opened = hover_card.apply_hover_card_action(HoverCardAction::TimerElapsed(1));
    let closing = hover_card.apply_hover_card_action(HoverCardAction::AnchorPointerLeft);
    let still_open =
        hover_card.apply_hover_card_action(HoverCardAction::TimerElapsed(CLOSE_DELAY_MS - 1));
    let closed = hover_card.apply_hover_card_action(HoverCardAction::TimerElapsed(1));

    assert_eq!(HoverCardEvent::OpenScheduled, scheduled);
    assert_eq!(HoverCardEvent::DelayPending, early);
    assert_eq!(HoverCardEvent::Opened, opened);
    assert_eq!(HoverCardEvent::CloseScheduled, closing);
    assert_eq!(HoverCardEvent::DelayPending, still_open);
    assert_eq!(HoverCardEvent::Closed, closed);
    assert!(!hover_card.is_open());
}

#[test]
fn hover_card_exposes_typed_content_slots() {
    let slots = PopoverSlots::new()
        .heading("Diagnostic detail")
        .body("Unused import")
        .footer("source: rustc")
        .action(PopoverActionSlot::new("fix-action", "Apply fix"));
    let hover_card = HoverCard::new("Diagnostic").slots(slots);

    assert_eq!("Diagnostic detail", hover_card.slots_model().heading);
    assert_eq!("Unused import", hover_card.slots_model().body);
    assert_eq!("source: rustc", hover_card.slots_model().footer);
    assert_eq!(1, hover_card.slots_model().actions.len());
}

#[test]
fn hover_card_render_uses_default_preview_when_all_slots_are_empty() {
    let node = UiNode::from(HoverCard::new("Diagnostic"));

    assert_eq!("Diagnostic", node.props().label);
    assert!(!node.props().interaction.open);
    assert_eq!(2, node.children().len());
    assert_eq!("Anchor", node.children()[0].props().label);
    assert_eq!("Rich preview", node.children()[1].props().label);
}

#[test]
fn hover_card_render_projects_rich_slots_and_both_action_sources() {
    let card = HoverCard::new("Diagnostic")
        .slots(
            PopoverSlots::new()
                .heading("Heading")
                .body("Body")
                .footer("Footer")
                .action(PopoverActionSlot::new("slot-action", "Slot action")),
        )
        .slot_action(PopoverActionSlot::new("legacy-action", "Legacy action"));
    let node = UiNode::from(card);
    let labels = node
        .children()
        .iter()
        .map(|child| child.props().label.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        vec![
            "Anchor",
            "Heading: Heading",
            "Body: Body",
            "Footer: Footer",
            "Slot action",
            "Legacy action",
        ],
        labels
    );
}
