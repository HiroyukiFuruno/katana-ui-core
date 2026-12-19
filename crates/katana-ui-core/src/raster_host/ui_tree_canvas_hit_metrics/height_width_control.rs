use super::{
    AbsoluteChildRect, BUTTON_SLOT_WIDTH, CHECKBOX_SLOT_WIDTH, DEFAULT_SLOT_WIDTH, TEXT_ADVANCE,
    TEXT_HEIGHT, TEXT_SLOT_PADDING, UiNode, UiNodeKind, UiVisualRole, dimension_px,
    logical_image_height,
};

pub(in super::super) fn absolute_child_rect(
    parent_x: usize,
    parent_y: usize,
    parent_width: usize,
    parent_height: usize,
    child: &UiNode,
) -> AbsoluteChildRect {
    let margin = &child.props().common.margin;
    let width = control_row_width(child, slot_width(child));
    let height = control_row_height(child, child_height(child));
    let right = dimension_px(&margin.right);
    let left = dimension_px(&margin.left);
    let bottom = dimension_px(&margin.bottom);
    let top = dimension_px(&margin.top);
    let x = if right > 0 {
        parent_x
            .saturating_add(parent_width.saturating_sub(width))
            .saturating_sub(right)
    } else {
        parent_x.saturating_add(left)
    };
    let y = if bottom > 0 {
        parent_y
            .saturating_add(parent_height.saturating_sub(height))
            .saturating_sub(bottom)
    } else {
        parent_y.saturating_add(top)
    };
    AbsoluteChildRect { x, y }
}

pub(in super::super) fn frame_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    node.children()
        .first()
        .map(child_height)
        .unwrap_or(TEXT_HEIGHT)
}

pub(in super::super) fn button_slot_width(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        requested
    } else {
        BUTTON_SLOT_WIDTH
    }
}

pub(in super::super) fn slot_width(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        return requested;
    }
    if node.props().visual_role == UiVisualRole::HoverSurface
        && let Some(child) = node.children().first()
    {
        return slot_width(child);
    }
    match node.kind() {
        UiNodeKind::ProgressBar => {
            super::super::ui_tree_canvas_progress::progress_dimensions(node).0
        }
        UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => {
            button_slot_width(node)
        }
        UiNodeKind::Text => text_slot_width(&node.props().label),
        UiNodeKind::Checkbox => CHECKBOX_SLOT_WIDTH,
        _ => DEFAULT_SLOT_WIDTH,
    }
}

pub(in super::super) fn control_row_width(node: &UiNode, fallback: usize) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        return requested;
    }
    let width = control_layout_width(node);
    if width > 0 { width } else { fallback }
}

pub(super) fn control_layout_width(node: &UiNode) -> usize {
    match node.kind() {
        UiNodeKind::Row => sum_with_gaps(
            node.children().iter().map(slot_width),
            node.children().len(),
            dimension_px(&node.props().common.gap),
        ),
        UiNodeKind::Column => node
            .children()
            .iter()
            .map(control_layout_width)
            .max()
            .unwrap_or(0),
        _ => slot_width(node),
    }
}

pub(in super::super) fn control_row_height(node: &UiNode, fallback: usize) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    let height = control_layout_height(node);
    if height > 0 { height } else { fallback }
}

pub(super) fn control_layout_height(node: &UiNode) -> usize {
    match node.kind() {
        UiNodeKind::Row => node
            .children()
            .iter()
            .map(control_layout_height)
            .max()
            .unwrap_or(0),
        UiNodeKind::Column => sum_with_gaps(
            node.children().iter().map(control_layout_height),
            node.children().len(),
            dimension_px(&node.props().common.gap),
        ),
        _ => control_item_height(node),
    }
}

pub(super) fn sum_with_gaps(values: impl Iterator<Item = usize>, len: usize, gap: usize) -> usize {
    let sum = values.sum::<usize>();
    sum.saturating_add(gap.saturating_mul(len.saturating_sub(1)))
}

pub(super) fn control_item_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    child_height(node)
}

pub(in super::super) fn child_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    if node.kind() == UiNodeKind::ImageSurface {
        let image = &node.props().image_surface;
        return logical_image_height(image);
    }
    TEXT_HEIGHT
}

pub(super) fn text_slot_width(text: &str) -> usize {
    text.chars()
        .count()
        .saturating_mul(TEXT_ADVANCE)
        .saturating_add(TEXT_SLOT_PADDING)
        .max(TEXT_SLOT_PADDING)
}
