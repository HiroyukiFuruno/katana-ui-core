use katana_ui_core::event::drag::{
    DRAG_CANCEL_REASON_KEYBOARD_ESCAPE, DragEvent, DragEventRouteNode, DragEventRouting,
};

use katana_ui_core::interaction::drag_and_drop::{
    AutoScrollEngine, AutoScrollPolicy, CONSUMER_TAG_PREFIX, DndPoint, DndRect, DragData,
    DragMetadata, DragSource, DropAcceptance, DropEffect, DropIndicator, DropIndicatorKind,
    DropIndicatorOrientation, DropTarget, KUC_TAG_PREFIX, KeyboardDragContext, KeyboardDragKey,
    KeyboardDragPhase, KeyboardDragState, KeyboardDropTargetFocus, OS_FILE_LIST_TAG, OS_TAG_PREFIX,
};

use katana_ui_core::render_model::UiNodeId;

#[test]
fn autoscroll_request_is_emitted_inside_edge_zone_and_accelerates() {
    let policy = AutoScrollPolicy::default()
        .edge_zone_px(24.0)
        .max_speed_px_per_tick(18.0);
    let viewport = DndRect::new(0.0, 0.0, 320.0, 200.0);
    let first = AutoScrollEngine::request(&policy, viewport, DndPoint::new(12.0, 6.0), 1);
    let later = AutoScrollEngine::request(&policy, viewport, DndPoint::new(12.0, 6.0), 5);

    assert!(first.is_some());
    assert!(later.is_some());
    let first_speed = first.map_or(0.0, |request| request.speed_px_per_tick);
    let later_speed = later.map_or(0.0, |request| request.speed_px_per_tick);
    assert!(later_speed > first_speed);
    assert!(
        AutoScrollEngine::request(
            &AutoScrollPolicy::disabled(),
            viewport,
            DndPoint::new(12.0, 6.0),
            5
        )
        .is_none()
    );
}

#[test]
fn disabled_nodes_are_skipped_in_drag_bubbling() {
    let route = DragEventRouting::bubble_route(
        UiNodeId::new("drop-zone"),
        vec![
            DragEventRouteNode::enabled(UiNodeId::new("panel")),
            DragEventRouteNode::disabled(UiNodeId::new("disabled-shell")),
            DragEventRouteNode::enabled(UiNodeId::new("root")),
        ],
    );
    let actual: Vec<&str> = route.iter().map(UiNodeId::as_str).collect();

    assert_eq!(["drop-zone", "panel", "root"], actual.as_slice());
}

#[path = "drag_and_drop_primitive_contract/drag_keyboard.rs"]
mod drag_keyboard;

#[path = "drag_and_drop_primitive_contract/drop_indicator_rejects.rs"]
mod drop_indicator_rejects;
