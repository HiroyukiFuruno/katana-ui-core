use super::*;

#[test]
fn placement_engine_flips_clamps_and_aligns_arrow() {
    let viewport = Rect::new(0, 0, 300, 200);
    let request = PlacementRequest::new(
        AnchorKind::virtual_rect(Rect::new(140, 180, 20, 10)),
        Placement::Bottom,
        Size::new(100, 80),
        viewport,
    )
    .priority([Placement::Bottom, Placement::Top])
    .offset(8)
    .clamp_margin(8)
    .arrow_size(10);

    let result = PlacementEngine::resolve(&request);

    assert_eq!(Placement::Top, result.placement_used);
    assert_eq!(Point::new(100, 92), result.position);
    assert_eq!(Some(50), result.arrow_offset);
    assert!(!result.clamped);
}

#[test]
fn placement_engine_resolve_function_is_deterministic() {
    let request = PlacementRequest::new(
        AnchorKind::virtual_rect(Rect::new(240, 180, 40, 24)),
        Placement::BottomEnd,
        Size::new(120, 80),
        Rect::new(0, 0, 320, 220),
    )
    .priority([Placement::BottomEnd, Placement::TopEnd])
    .offset(4)
    .clamp_margin(8)
    .arrow_size(10);

    let first = PlacementEngine::resolve_placement(&request);
    let second = PlacementEngine::resolve_placement(&request);

    assert_eq!(first, second);
    assert_eq!(Placement::TopEnd, first.placement_used);
    assert!(first.arrow_offset.is_some());
}

#[test]
fn disclosure_and_selection_molecules_delegate_panel_placement_to_shared_engine() {
    let viewport = Rect::new(0, 0, 320, 220);
    let request = PlacementRequest::new(
        AnchorKind::virtual_rect(Rect::new(120, 190, 40, 24)),
        Placement::BottomStart,
        Size::new(120, 80),
        viewport,
    )
    .offset(4)
    .clamp_margin(8);
    let tooltip = Tooltip::new("Tooltip");
    let popover = Popover::new("Popover");
    let hover_card = HoverCard::new("Hover card");
    let menu = Menu::new("Menu");
    let menu_button = MenuButton::new("Menu button");
    let select_box = SelectBox::new("Select box");
    let combo_box = ComboBox::new("Combo box");

    assert_eq!(
        Placement::Top,
        tooltip.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::Top,
        hover_card.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::TopStart,
        popover.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::TopStart,
        menu.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::TopStart,
        menu_button.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::TopStart,
        select_box.resolve_panel_placement(&request).placement_used
    );
    assert_eq!(
        Placement::TopStart,
        combo_box.resolve_panel_placement(&request).placement_used
    );
}

#[test]
fn tooltip_toggle_action_opens_and_closes_without_hover_or_focus_policy() {
    let mut tooltip = Tooltip::new("Tooltip").open(false);
    let opened = tooltip.apply_action(&UiAction::tooltip_toggle(tooltip.state_id().clone()));
    let closed = tooltip.apply_action(&UiAction::tooltip_toggle(tooltip.state_id().clone()));

    assert!(opened.handled);
    assert!(opened.after.open);
    assert!(closed.handled);
    assert!(!closed.after.open);
}

#[test]
fn placement_engine_covers_anchor_and_placement_matrix() {
    let viewport = Rect::new(0, 0, 640, 480);
    let anchors = [
        AnchorKind::node_rect(UiNodeId::new("toolbar-button"), Rect::new(220, 160, 40, 28)),
        AnchorKind::virtual_rect(Rect::new(300, 220, 80, 32)),
        AnchorKind::pointer(Point::new(420, 240)),
    ];
    let placements = [
        Placement::Top,
        Placement::TopStart,
        Placement::TopEnd,
        Placement::Right,
        Placement::RightStart,
        Placement::RightEnd,
        Placement::Bottom,
        Placement::BottomStart,
        Placement::BottomEnd,
        Placement::Left,
        Placement::LeftStart,
        Placement::LeftEnd,
    ];

    for anchor in anchors {
        for placement in placements {
            let request =
                PlacementRequest::new(anchor.clone(), placement, Size::new(120, 60), viewport)
                    .offset(6)
                    .clamp_margin(4)
                    .arrow_size(8);
            let result = PlacementEngine::resolve(&request);

            assert!(viewport.contains_panel(result.position, Size::new(120, 60)));
            assert!(result.arrow_offset.is_some());
        }
    }

    let oversized = PlacementRequest::new(
        AnchorKind::pointer(Point::new(2, 2)),
        Placement::Top,
        Size::new(100, 100),
        Rect::new(0, 0, 20, 20),
    )
    .clamp_margin(8);
    assert_eq!(
        Point::new(8, 8),
        PlacementEngine::resolve(&oversized).position
    );
}
