use super::{
    UiCursor, UiNode, UiNodeKind, UiTreeHitRect, UiTreeHostActionHit, UiTreeRenderArea,
    dimension_px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScrollHitClip {
    Viewport,
    Document,
}

pub(super) fn node_cursor(node: &UiNode) -> UiCursor {
    node.props().common.cursor
}

pub(super) fn duplicate_panel_label(parent: &UiNode, child: &UiNode) -> bool {
    child.kind() == UiNodeKind::Text && child.props().label == parent.props().label
}

pub(super) fn scroll_source_y(node: &UiNode, area: UiTreeRenderArea) -> f32 {
    (node.props().scroll_area.offset_y as f32 + area.scroll_y.max(0.0)).max(0.0)
}

pub(super) fn clip_scroll_hit(
    mut hit: UiTreeHostActionHit,
    viewport_x: usize,
    viewport_y: usize,
    viewport_width: usize,
    viewport_height: usize,
    source_y: f32,
) -> Option<UiTreeHostActionHit> {
    let visible_left = hit.rect.x;
    let visible_right = hit
        .rect
        .x
        .saturating_add(hit.rect.width)
        .min(viewport_width);
    let visible_top = (hit.rect.y as f32).max(source_y);
    let visible_bottom =
        (hit.rect.y.saturating_add(hit.rect.height) as f32).min(source_y + viewport_height as f32);
    if visible_right <= visible_left || visible_bottom <= visible_top {
        return None;
    }
    hit.rect = UiTreeHitRect {
        x: viewport_x.saturating_add(visible_left),
        y: viewport_y.saturating_add((visible_top - source_y).round().max(0.0) as usize),
        width: visible_right.saturating_sub(visible_left),
        height: (visible_bottom - visible_top).round().max(1.0) as usize,
    };
    Some(hit)
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ContainerPadding {
    pub(super) left: usize,
    pub(super) right: usize,
    pub(super) top: usize,
    pub(super) bottom: usize,
}

impl ContainerPadding {
    pub(super) fn from_node(node: &UiNode) -> Self {
        Self {
            left: dimension_px(&node.props().common.padding.left),
            right: dimension_px(&node.props().common.padding.right),
            top: dimension_px(&node.props().common.padding.top),
            bottom: dimension_px(&node.props().common.padding.bottom),
        }
    }
}

pub(super) fn child_render_area(
    area: UiTreeRenderArea,
    node: &UiNode,
    child_x: usize,
    padding: ContainerPadding,
) -> UiTreeRenderArea {
    let available_width = area
        .width
        .saturating_sub(padding.left)
        .saturating_sub(padding.right);
    let requested_width = dimension_px(&node.props().common.width);
    let width = if requested_width > 0 {
        requested_width.min(available_width)
    } else {
        available_width
    };
    UiTreeRenderArea {
        x: child_x,
        y: area.y,
        width,
        height: area.height,
        scroll_y: area.scroll_y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_assert::KucTestExpect;
    use katana_ui_core::render_model::{UiCursor, UiHostActionPlan, UiHostActionSpec, UiNodeId};

    const SCROLL_AREA_WIDTH: usize = 100;
    const SCROLL_AREA_HEIGHT: usize = 40;
    const SCROLL_OFFSET_Y: f32 = 3.5;
    const CLIP_X: usize = 10;
    const CLIP_Y: usize = 20;
    const CLIP_WIDTH: usize = 16;
    const CLIP_HEIGHT: usize = 10;
    const CLIP_SCROLL_OFFSET_Y: f32 = 8.0;
    const REQUESTED_WIDTH: u16 = 30;
    const CHILD_X: usize = 5;
    const HORIZONTAL_PADDING: usize = 2;

    #[test]
    fn hit_geometry_covers_duplicate_scroll_clip_and_requested_width() {
        assert_duplicate_panel_label_contract();
        let area = scroll_area();
        assert_scroll_hit_clipping(area);
        assert_requested_child_width(area);
    }

    fn assert_duplicate_panel_label_contract() {
        let parent = UiNode::new(UiNodeKind::Panel, "same");
        let child = UiNode::new(UiNodeKind::Text, "same");
        assert!(duplicate_panel_label(&parent, &child));
        assert!(!duplicate_panel_label(
            &parent,
            &UiNode::new(UiNodeKind::Button, "same")
        ));
    }

    fn scroll_area() -> UiTreeRenderArea {
        let node = UiNode::new(UiNodeKind::ScrollArea, "");
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: SCROLL_AREA_WIDTH,
            height: SCROLL_AREA_HEIGHT,
            scroll_y: SCROLL_OFFSET_Y,
        };
        assert_eq!(SCROLL_OFFSET_Y, scroll_source_y(&node, area));
        area
    }

    fn assert_scroll_hit_clipping(_area: UiTreeRenderArea) {
        let hit = UiTreeHostActionHit {
            action: UiHostActionPlan::new(
                UiNodeId::new("target"),
                UiHostActionSpec::command("test", "Test"),
            ),
            rect: UiTreeHitRect {
                x: 2,
                y: 5,
                width: CLIP_WIDTH + HORIZONTAL_PADDING * 2,
                height: CLIP_HEIGHT * 2,
            },
            cursor: UiCursor::Pointer,
        };
        let clipped = clip_scroll_hit(
            hit.clone(),
            CLIP_X,
            CLIP_Y,
            CLIP_WIDTH,
            CLIP_HEIGHT,
            CLIP_SCROLL_OFFSET_Y,
        )
        .kuc_unwrap();
        assert_eq!(
            (12, 20, 14, 10),
            (
                clipped.rect.x,
                clipped.rect.y,
                clipped.rect.width,
                clipped.rect.height
            )
        );
        assert!(clip_scroll_hit(hit, 0, 0, 1, 1, SCROLL_AREA_WIDTH as f32).is_none());
    }

    fn assert_requested_child_width(area: UiTreeRenderArea) {
        let requested = UiNode::new(UiNodeKind::Column, "").width(
            katana_ui_core::render_model::UiDimension::px(REQUESTED_WIDTH),
        );
        assert_eq!(
            usize::from(REQUESTED_WIDTH),
            child_render_area(
                area,
                &requested,
                CHILD_X,
                ContainerPadding {
                    left: HORIZONTAL_PADDING,
                    right: HORIZONTAL_PADDING,
                    top: 0,
                    bottom: 0,
                },
            )
            .width
        );
    }
}
