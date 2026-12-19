use super::{
    AUTOSCROLL_EDGE_WIDTH, DragAndDropAction, LayoutRect, RAIL_HEIGHT, RAIL_WIDTH, RAIL_X, RAIL_Y,
    RESIZE_HANDLE_SIZE, SOURCE_HEIGHT, SOURCE_WIDTH, SOURCE_X, SOURCE_Y, TARGET_HEIGHT,
    TARGET_WIDTH, TARGET_X, TARGET_Y,
};

pub(in super::super) fn action_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
) -> Option<DragAndDropAction> {
    if source_rect(origin_x, origin_y).contains(x, y) {
        return Some(DragAndDropAction::StartPointer);
    }
    if resize_target_rect(origin_x, origin_y).contains(x, y) {
        return Some(DragAndDropAction::ResizeTarget);
    }
    if target_rect(origin_x, origin_y).contains(x, y) {
        return Some(DragAndDropAction::DropPointer);
    }
    if autoscroll_edge_rect(origin_x, origin_y).contains(x, y) {
        return Some(DragAndDropAction::ScrollEdge);
    }
    if rail_rect(origin_x, origin_y).contains(x, y) {
        return Some(DragAndDropAction::KeyboardCancel);
    }
    None
}

pub(in super::super) fn source_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + SOURCE_X,
        origin_y + SOURCE_Y,
        SOURCE_WIDTH,
        SOURCE_HEIGHT,
    )
}

pub(in super::super) fn target_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + TARGET_X,
        origin_y + TARGET_Y,
        TARGET_WIDTH,
        TARGET_HEIGHT,
    )
}

pub(in super::super) fn rail_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + RAIL_X,
        origin_y + RAIL_Y,
        RAIL_WIDTH,
        RAIL_HEIGHT,
    )
}

pub(in super::super) fn autoscroll_edge_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + RAIL_X,
        origin_y + RAIL_Y,
        AUTOSCROLL_EDGE_WIDTH,
        RAIL_HEIGHT,
    )
}

pub(in super::super) fn resize_target_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + TARGET_X + TARGET_WIDTH - RESIZE_HANDLE_SIZE,
        origin_y + TARGET_Y + TARGET_HEIGHT - RESIZE_HANDLE_SIZE,
        RESIZE_HANDLE_SIZE,
        RESIZE_HANDLE_SIZE,
    )
}
