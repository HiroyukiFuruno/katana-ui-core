use super::{auto_hover_text_child, logical_node_height};

use crate::atom::Text;

use crate::raster_host::{
    Canvas, UiTreeCanvasRenderer, UiTreeDocumentTypography, UiTreeRenderArea, UiTreeSurfaceHost,
    UiTreeTextRoleBaselineTypography,
};

use crate::render_model::{
    UiDimension, UiNode, UiNodeId, UiNodeKind, UiScrollAreaProps, UiTree, UiVisualRole,
};

use crate::theme::ThemeSnapshot;

const EXPLICIT_HEIGHT: u16 = 40;

const FRACTIONAL_LINE_BOX: f32 = 31.5;

const AREA_WIDTH: usize = 160;

const AREA_HEIGHT: usize = 80;

const PARTIAL_SCROLL_OFFSET: u32 = 16;

fn partial_scroll_tree(hovered: bool) -> UiTree {
    let content = UiNode::new(UiNodeKind::Column, "")
        .child(partial_scroll_text("target"))
        .child(partial_scroll_text("following"))
        .child(partial_scroll_text("following-second"));
    let tree = UiTree::new(
        UiNode::new(UiNodeKind::ScrollArea, "")
            .scroll_area(UiScrollAreaProps {
                offset_y: PARTIAL_SCROLL_OFFSET,
                viewport_width: AREA_WIDTH as u32,
                viewport_height: AREA_HEIGHT as u32,
                content_width: AREA_WIDTH as u32,
                content_height: (AREA_HEIGHT as u32).saturating_add(PARTIAL_SCROLL_OFFSET),
                ..UiScrollAreaProps::default()
            })
            .child(content),
    );
    if hovered {
        tree.with_hover_surface_for_node_id(Some(&UiNodeId::new("target")))
    } else {
        tree
    }
}

fn assert_canvas_rect_is_unchanged(
    normal: &Canvas,
    hovered: &Canvas,
    rect: crate::raster_host::UiTreeHitRect,
) {
    for y in rect.y..rect.y.saturating_add(rect.height) {
        for x in rect.x..rect.x.saturating_add(rect.width) {
            assert_eq!(
                normal.pixels()[y * AREA_WIDTH + x],
                hovered.pixels()[y * AREA_WIDTH + x],
                "hover must not shift following glyphs"
            );
        }
    }
}

fn node_rect(
    hits: &[crate::raster_host::UiTreeNodeHit],
    node_id: &str,
) -> crate::raster_host::UiTreeHitRect {
    hits.iter()
        .find(|hit| hit.node_id.as_str() == node_id)
        .expect("viewport node hit")
        .rect
}

#[path = "ui_tree_canvas_scroll_hover_surface_tests/text_hover_auto.rs"]
mod text_hover_auto;
use text_hover_auto::partial_scroll_text;
