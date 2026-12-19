use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::event::UiEvent;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::layout::{
    Alignment, Length, ScrollArea, ScrollAreaAction, ScrollAreaEvent, ScrollAxis, ScrollEdge,
    ScrollRejectionReason, ScrollbarPlacement, ScrollbarVisibility,
};

use katana_ui_core::render_model::{
    UiAlignItems, UiDimension, UiNodeKind, UiRect, UiScrollAreaAxis, UiScrollbarPlacement,
    UiScrollbarVisibility, UiTree,
};

#[test]
fn invalid_viewport_wrong_target_hidden_scrollbar_and_rejection_are_explicit() {
    let mut invalid = ScrollArea::new()
        .axis(ScrollAxis::Both)
        .viewport(0, 100)
        .content_extent(300, 300);
    assert_eq!(
        vec![ScrollAreaEvent::ScrollCommandRejected {
            target: invalid.state_id().clone(),
            reason: ScrollRejectionReason::InvalidExtent,
        }],
        invalid.apply_scroll_action(ScrollAreaAction::ScrollIntoView {
            target_rect: UiRect::new(20, 20, 40, 40),
        })
    );

    let mut area = ScrollArea::new()
        .axis(ScrollAxis::Vertical)
        .viewport(100, 100)
        .content_extent(100, 300);
    let other = ScrollArea::new();
    let ignored = area.apply_action(&UiAction::scroll_to(other.state_id().clone(), 0, 40));
    assert!(!ignored.handled);
    assert!(ignored.callback_log.is_empty());

    let visibility = area.apply_action(&UiAction::scrollbar_visibility(
        area.state_id().clone(),
        UiScrollbarVisibility::Hidden,
    ));
    assert!(visibility.handled);

    let rejected = area.apply_action(&UiAction::scroll_by(area.state_id().clone(), 20, 0));
    assert!(!rejected.handled);
    assert_eq!(
        "ScrollCommandRejected(AxisMismatch)",
        rejected.callback_log[0].after
    );
}

#[path = "scroll_area_contract/scroll_area_axis.rs"]
mod scroll_area_axis;

#[path = "scroll_area_contract/scroll_edge_action.rs"]
mod scroll_edge_action;
