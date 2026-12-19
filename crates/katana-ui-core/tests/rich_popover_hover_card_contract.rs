use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::interaction::placement::{
    AnchorKind, Placement, PlacementConsumer, PlacementEngine, PlacementRequest, Point, Rect, Size,
};

use katana_ui_core::molecule::{
    ComboBox, ContextMenuAnchor, ContextMenuPlacement, ContextMenuPlacementResolver,
    ContextMenuSize, ContextMenuViewport, HoverCard, HoverCardAction, HoverCardDelayState,
    HoverCardEvent, Menu, MenuButton, Popover, PopoverActionSlot, PopoverArrowSpec,
    PopoverFocusManagement, PopoverSlots, SelectBox, Tooltip,
};

use katana_ui_core::render_model::{
    UiNode, UiNodeId, UiPopoverFocusManagement, UiPopoverPlacement,
};

const OPEN_DELAY_MS: u16 = 100;

const CLOSE_DELAY_MS: u16 = 50;

#[test]
fn popover_focus_and_render_mapping_cover_all_remaining_typed_variants() {
    let node_focus = UiNodeId::new("explicit-focus");
    let explicit = Popover::new("Explicit")
        .focus_management(PopoverFocusManagement::NodeId(node_focus.clone()))
        .keep_open_on_inner_focus(true);
    assert_eq!(Some(node_focus), explicit.open_focus_target());
    assert!(matches!(
        explicit.focus_management_model(),
        PopoverFocusManagement::NodeId(_)
    ));
    assert!(explicit.keeps_open_on_inner_focus());
    assert_eq!(
        None,
        Popover::new("None")
            .focus_management(PopoverFocusManagement::None)
            .open_focus_target()
    );

    for (value, expected) in [
        ("top", UiPopoverPlacement::Top),
        ("top-start", UiPopoverPlacement::TopStart),
        ("top-end", UiPopoverPlacement::TopEnd),
        ("right", UiPopoverPlacement::Right),
        ("right-start", UiPopoverPlacement::RightStart),
        ("right-end", UiPopoverPlacement::RightEnd),
        ("bottom", UiPopoverPlacement::Bottom),
        ("bottom-end", UiPopoverPlacement::BottomEnd),
        ("left", UiPopoverPlacement::Left),
        ("left-start", UiPopoverPlacement::LeftStart),
        ("left-end", UiPopoverPlacement::LeftEnd),
    ] {
        let node = UiNode::from(Popover::new("Mapped").placement(value));
        assert_eq!(expected, node.props().popover.placement);
    }

    let all_engine_placements = [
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
    let node = UiNode::from(
        Popover::new("Mapped")
            .focus_management(PopoverFocusManagement::NodeId(UiNodeId::new("focus")))
            .auto_flip_priority(all_engine_placements),
    );
    assert_eq!(
        UiPopoverFocusManagement::NodeId,
        node.props().popover.focus_management
    );
    assert_eq!(12, node.props().popover.auto_flip_priority.len());
}

#[path = "rich_popover_hover_card_contract/focus_card_hover.rs"]
mod focus_card_hover;

#[path = "rich_popover_hover_card_contract/card_hover_slots.rs"]
mod card_hover_slots;

#[path = "rich_popover_hover_card_contract/engine_placement.rs"]
mod engine_placement;
