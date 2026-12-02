use super::ui_tree_canvas_types::UiTreeRenderArea;
use crate::raster_host::ui_tree_canvas_image_metrics::logical_image_height;
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiPosition, UiVisualRole};

pub(super) const TEXT_HEIGHT: usize = 20;
pub(super) const NODE_GAP: usize = 8;
pub(super) const INDENT: usize = 16;
pub(super) const BUTTON_DRAW_WIDTH: usize = 96;
pub(super) const BUTTON_SLOT_WIDTH: usize = 104;
pub(super) const TOGGLE_TRACK_WIDTH: usize = 48;
pub(super) const TOGGLE_TRACK_HEIGHT: usize = 22;
const CHECKBOX_SLOT_WIDTH: usize = 28;
const DEFAULT_SLOT_WIDTH: usize = 104;
const TEXT_ADVANCE: usize = 10;
const TEXT_SLOT_PADDING: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct AbsoluteChildRect {
    pub x: usize,
    pub y: usize,
}

pub(super) fn absolute_child_rect(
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

pub(super) fn has_absolute_child(node: &UiNode) -> bool {
    node.children().iter().any(is_absolute)
}

pub(super) fn is_absolute(node: &UiNode) -> bool {
    node.props().common.position == UiPosition::Absolute
}

pub(super) fn frame_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    node.children()
        .first()
        .map(child_height)
        .unwrap_or(TEXT_HEIGHT)
}

pub(super) fn should_draw_container_label(node: &UiNode) -> bool {
    !node.props().label.trim().is_empty() && !is_layout_container(node)
}

pub(super) fn button_dimensions(node: &UiNode) -> (usize, usize) {
    let requested_width = dimension_px(&node.props().common.width);
    let requested_height = dimension_px(&node.props().common.height);
    (
        if requested_width > 0 {
            requested_width
        } else {
            BUTTON_DRAW_WIDTH
        },
        if requested_height > 0 {
            requested_height
        } else {
            TEXT_HEIGHT
        },
    )
}

pub(super) const fn toggle_dimensions() -> (usize, usize) {
    (TOGGLE_TRACK_WIDTH, TOGGLE_TRACK_HEIGHT)
}

pub(super) fn button_slot_width(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        requested
    } else {
        BUTTON_SLOT_WIDTH
    }
}

pub(super) fn child_container_x(node: &UiNode, x: usize) -> usize {
    if is_layout_container(node) {
        return x;
    }
    let indent = if node.kind() == UiNodeKind::Card {
        node.props().common.child_indent.map_or(INDENT, usize::from)
    } else {
        INDENT
    };
    x.saturating_add(indent)
}

pub(super) fn row_indent(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.left)
}

pub(super) fn slot_width(node: &UiNode) -> usize {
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
        UiNodeKind::ProgressBar => super::ui_tree_canvas_progress::progress_dimensions(node).0,
        UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => {
            button_slot_width(node)
        }
        UiNodeKind::Text => text_slot_width(&node.props().label),
        UiNodeKind::Checkbox => CHECKBOX_SLOT_WIDTH,
        _ => DEFAULT_SLOT_WIDTH,
    }
}

pub(super) fn control_row_width(node: &UiNode, fallback: usize) -> usize {
    let requested = dimension_px(&node.props().common.width);
    if requested > 0 {
        return requested;
    }
    let width = control_layout_width(node);
    if width > 0 { width } else { fallback }
}

fn control_layout_width(node: &UiNode) -> usize {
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

pub(super) fn control_row_height(node: &UiNode, fallback: usize) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    let height = control_layout_height(node);
    if height > 0 { height } else { fallback }
}

fn control_layout_height(node: &UiNode) -> usize {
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

fn sum_with_gaps(values: impl Iterator<Item = usize>, len: usize, gap: usize) -> usize {
    let sum = values.sum::<usize>();
    sum.saturating_add(gap.saturating_mul(len.saturating_sub(1)))
}

fn control_item_height(node: &UiNode) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    child_height(node)
}

pub(super) fn remaining_width(area: UiTreeRenderArea, x: usize) -> usize {
    area.width.saturating_sub(x.saturating_sub(area.x)).max(1)
}

pub(super) fn dimension_px(value: &UiDimension) -> usize {
    match value {
        UiDimension::Px(value) => usize::from(*value),
        _ => 0,
    }
}

pub(super) fn child_height(node: &UiNode) -> usize {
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

pub(super) fn render_origin_y(root: &UiNode, area: UiTreeRenderArea) -> usize {
    if root.kind() == UiNodeKind::ScrollArea {
        return area.y;
    }
    area.y
        .saturating_sub(area.scroll_y.round().max(0.0) as usize)
}

fn is_layout_container(node: &UiNode) -> bool {
    matches!(
        node.kind(),
        UiNodeKind::AlignCenter
            | UiNodeKind::AlignNode
            | UiNodeKind::Column
            | UiNodeKind::Grid
            | UiNodeKind::Row
            | UiNodeKind::Stack
    )
}

fn text_slot_width(text: &str) -> usize {
    text.chars()
        .count()
        .saturating_mul(TEXT_ADVANCE)
        .saturating_add(TEXT_SLOT_PADDING)
        .max(TEXT_SLOT_PADDING)
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::render_model::UiCommonProps;

    #[test]
    fn default_and_nested_metrics_cover_unrequested_control_dimensions() {
        let child = UiNode::new(UiNodeKind::Text, "child").height(UiDimension::Px(37));
        let frame = UiNode::new(UiNodeKind::Stack, "").child(child);
        assert_eq!(37, frame_height(&frame));
        assert_eq!(
            TEXT_HEIGHT,
            frame_height(&UiNode::new(UiNodeKind::Stack, ""))
        );

        let button = UiNode::new(UiNodeKind::Button, "button");
        assert_eq!((BUTTON_DRAW_WIDTH, TEXT_HEIGHT), button_dimensions(&button));
        assert_eq!(BUTTON_SLOT_WIDTH, button_slot_width(&button));
        assert_eq!(BUTTON_SLOT_WIDTH, slot_width(&button));

        let explicit = UiNode::new(UiNodeKind::Button, "explicit").width(UiDimension::Px(42));
        assert_eq!(42, button_slot_width(&explicit));
        let hover = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .child(explicit);
        assert_eq!(42, slot_width(&hover));

        let text = UiNode::new(UiNodeKind::Text, "text");
        assert_eq!(26, child_container_x(&text, 10));
        let row = UiNode::new(UiNodeKind::Row, "");
        assert_eq!(10, child_container_x(&row, 10));
        let card_default = UiNode::new(UiNodeKind::Card, "Card");
        let card_unindented = card_default
            .clone()
            .common(UiCommonProps::default().child_indent(0));
        let card_custom = card_default
            .clone()
            .common(UiCommonProps::default().child_indent(24));
        assert_eq!(10 + INDENT, child_container_x(&card_default, 10));
        assert_eq!(10, child_container_x(&card_unindented, 10));
        assert_eq!(34, child_container_x(&card_custom, 10));
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 100,
            height: 40,
            scroll_y: 0.0,
        };
        assert_eq!(
            90,
            remaining_width(area, child_container_x(&card_unindented, 10))
        );
        assert_eq!(
            66,
            remaining_width(area, child_container_x(&card_custom, 10))
        );
    }

    #[test]
    fn metrics_use_progress_slot_and_empty_container_fallbacks() {
        let progress = UiNode::new(UiNodeKind::ProgressBar, "progress");
        assert_eq!(
            crate::raster_host::ui_tree_canvas_progress::progress_dimensions(&progress).0,
            slot_width(&progress)
        );

        let empty_row = UiNode::new(UiNodeKind::Row, "");
        let empty_column = UiNode::new(UiNodeKind::Column, "");
        assert_eq!(73, control_row_width(&empty_row, 73));
        assert_eq!(29, control_row_height(&empty_column, 29));
    }

    #[test]
    fn metrics_cover_absolute_row_column_image_and_scroll_boundaries() {
        assert_absolute_metrics();
        assert_row_and_column_metrics();
        assert_image_and_scroll_metrics();
    }

    fn assert_absolute_metrics() {
        use katana_ui_core::render_model::{UiEdgeInsets, UiPosition};
        let absolute = UiNode::new(UiNodeKind::Button, "absolute")
            .width(UiDimension::Px(30))
            .height(UiDimension::Px(10))
            .margin(UiEdgeInsets {
                top: UiDimension::Px(2),
                right: UiDimension::Px(5),
                bottom: UiDimension::Px(7),
                left: UiDimension::Px(3),
            })
            .position(UiPosition::Absolute);
        let rect = absolute_child_rect(10, 20, 100, 50, &absolute);
        assert_eq!(75, rect.x);
        assert_eq!(53, rect.y);

        let parent = UiNode::new(UiNodeKind::Stack, "").child(absolute.clone());
        assert!(has_absolute_child(&parent));
        assert!(is_absolute(&absolute));
        assert_eq!(3, row_indent(&absolute));
    }

    fn assert_row_and_column_metrics() {
        use katana_ui_core::render_model::UiCommonProps;
        let row = UiNode::new(UiNodeKind::Row, "")
            .common(UiCommonProps::default().gap(UiDimension::Px(3)))
            .child(
                UiNode::new(UiNodeKind::Button, "first")
                    .width(UiDimension::Px(10))
                    .height(UiDimension::Px(11)),
            )
            .child(UiNode::new(UiNodeKind::Checkbox, "second"));
        assert_eq!(41, control_row_width(&row, 1));
        assert_eq!(TEXT_HEIGHT, control_row_height(&row, 1));

        let column = UiNode::new(UiNodeKind::Column, "")
            .common(UiCommonProps::default().gap(UiDimension::Px(2)))
            .child(row.clone())
            .child(UiNode::new(UiNodeKind::Text, "wide"));
        assert_eq!(56, control_row_width(&column, 1));
        assert!(control_row_height(&column, 1) > TEXT_HEIGHT);

        assert!(should_draw_container_label(&UiNode::new(
            UiNodeKind::Card,
            "Card"
        )));
        assert!(!should_draw_container_label(&UiNode::new(
            UiNodeKind::Stack,
            "Stack"
        )));
    }

    fn assert_image_and_scroll_metrics() {
        use katana_ui_core::render_model::UiImageSurfaceProps;
        let image = UiImageSurfaceProps::new("image", 4, 2, vec![0xff; 4 * 2 * 4])
            .expect("test image must be valid");
        let image_node = UiNode::new(UiNodeKind::ImageSurface, "").image_surface(image);
        assert_eq!(2, child_height(&image_node));
        assert_eq!(0, dimension_px(&UiDimension::Percent(50)));
        assert_eq!(
            1,
            remaining_width(
                UiTreeRenderArea {
                    x: 4,
                    y: 0,
                    width: 8,
                    height: 1,
                    scroll_y: 0.0,
                },
                20,
            )
        );
        let area = UiTreeRenderArea {
            x: 2,
            y: 9,
            width: 20,
            height: 10,
            scroll_y: 4.0,
        };
        assert_eq!(
            5,
            render_origin_y(&UiNode::new(UiNodeKind::Stack, ""), area)
        );
        assert_eq!(
            9,
            render_origin_y(&UiNode::new(UiNodeKind::ScrollArea, ""), area)
        );
    }
}
