use super::{
    Canvas, UiTreeDocumentTypography, UiTreeRenderArea, UiTreeSurfaceHost,
    UiTreeTextRoleBaselineTypography,
};

use crate::test_assert::KucTestExpect;

use katana_ui_core::atom::Text;

use katana_ui_core::layout::{Alignment, Row};

use katana_ui_core::render_model::{UiDimension, UiHostActionSpec, UiNode, UiNodeId, UiNodeKind};

use katana_ui_core::theme::ThemeSnapshot;

const AREA_WIDTH: usize = 160;

const AREA_HEIGHT: usize = 80;

const ROW_HEIGHT: usize = 28;

const BODY_FONT_SIZE: f32 = 14.0;

const BODY_LINE_BOX_HEIGHT: f32 = 21.0;

const BODY_BASELINE: f32 = 15.0;

const HEADING_FONT_SIZE: f32 = 20.0;

const HEADING_LINE_BOX_HEIGHT: f32 = 31.5;

const HEADING_BASELINE: f32 = 20.0;

#[test]
fn auto_height_center_row_keeps_start_and_centers_non_text_child() {
    let host = host();
    let auto_row: UiNode = Row::new()
        .align(Alignment::Center)
        .child(action_text("body", "auto", "WWWW"))
        .into();
    let button = UiNode::new(UiNodeKind::Button, "Button")
        .stable_node_id(UiNodeId::new("button"))
        .host_action(UiHostActionSpec::command("button", "button"));
    let fixed_row: UiNode = Row::new().align(Alignment::Center).child(button).into();
    let fixed_row = fixed_row.height(UiDimension::px(ROW_HEIGHT as u16));

    let auto_hits = host.document_node_hits(&auto_row, area());
    let fixed_hits = host.document_node_hits(&fixed_row, area());

    assert_eq!(0, node_hit(&auto_hits, "auto").rect.y);
    assert_eq!(4, node_hit(&fixed_hits, "button").rect.y);
    let fixed_actions = host.document_host_action_hits(&fixed_row, area());
    assert_eq!(
        node_hit(&fixed_hits, "button").rect,
        action_hit(&fixed_actions, "button").rect,
    );
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, 0);
    let empty_canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, 0);
    host.render(&mut canvas, &fixed_row, area());
    let (paint_top, paint_bottom) = glyph_bounds(&canvas, &empty_canvas);
    let hit = node_hit(&fixed_hits, "button").rect;
    assert_eq!(hit.y, paint_top);
    assert_eq!(hit.y + hit.height - 1, paint_bottom);
}

fn host() -> UiTreeSurfaceHost {
    UiTreeSurfaceHost::with_document_typography(
        ThemeSnapshot::dark(),
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(
                BODY_FONT_SIZE,
                BODY_LINE_BOX_HEIGHT,
                BODY_BASELINE,
            ))
            .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(
                HEADING_FONT_SIZE,
                HEADING_LINE_BOX_HEIGHT,
                HEADING_BASELINE,
            )),
    )
}

fn empty_text(role: &str) -> UiNode {
    Text::new("").text_role(role).into()
}

fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    }
}

fn glyph_bounds(canvas: &Canvas, empty_canvas: &Canvas) -> (usize, usize) {
    let mut top = canvas.height();
    let mut bottom = 0;
    for (index, (pixel, empty_pixel)) in canvas
        .pixels()
        .iter()
        .zip(empty_canvas.pixels())
        .enumerate()
    {
        if pixel != empty_pixel {
            let y = index / canvas.width();
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    (top, bottom)
}

#[path = "ui_tree_surface_host_row_alignment_tests/row_centered_start.rs"]
mod row_centered_start;
use row_centered_start::{action_hit, action_text, node_hit};
