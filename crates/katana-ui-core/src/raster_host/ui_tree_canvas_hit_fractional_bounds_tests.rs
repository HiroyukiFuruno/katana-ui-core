use super::*;

use crate::raster_host::{
    UiTreeDocumentTypography, UiTreeNodeHit, UiTreeTextRoleBaselineTypography,
};

use crate::test_assert::KucTestExpect;

use katana_ui_core::atom::{Spacer, Text};

use katana_ui_core::layout::Stack;

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiHostActionSpec, UiInteractionState, UiNode,
    UiNodeId, UiNodeKind, UiPosition, UiScrollAreaProps, UiTextSpan, UiTextWrapMode,
};

const AREA_WIDTH: usize = 240;

const AREA_HEIGHT: usize = 180;

const BODY_FONT_SIZE: f32 = 16.0;

const BODY_LINE_BOX: f32 = 21.0;

const BODY_BASELINE: f32 = 12.5;

const HEADING_FONT_SIZE: f32 = 24.0;

const HEADING_LINE_BOX: f32 = 31.5;

const HEADING_BASELINE: f32 = 18.5;

const ROOT_PADDING_TOP: u16 = 24;

const SPACER_HEIGHT: u16 = 20;

const INTEGER_TOP: u16 = 31;

const ONE_PIXEL_HEIGHT: u16 = 1;

const FRACTIONAL_TOP: usize = 31;

const FRACTIONAL_HEIGHT: usize = 33;

const TWO_LINE_TOP: usize = 75;

const TWO_LINE_HEIGHT: usize = 43;

const INTEGER_HEIGHT: usize = 42;

const RETINA_SCALE: usize = 2;

const LEGACY_INTEGER_TEXT_HEIGHT: usize = 20;

const LEGACY_FRACTIONAL_TEXT_HEIGHT: usize = 21;

const LEGACY_LAST_HOVER_ROW: usize = 51;

#[test]
fn fractional_document_link_line_keeps_its_existing_line_clip_height() {
    let root =
        UiNode::new(UiNodeKind::Column, "")
            .child(heading("leading"))
            .child(
                UiNode::from(Text::new("Heading").text_role("heading").text_spans(vec![
                    UiTextSpan {
                        text: "Heading".to_owned(),
                        style: Default::default(),
                        link_target: "https://example.test/heading".to_owned(),
                    },
                ]))
                .stable_node_id(UiNodeId::new("target")),
            );
    let node = node_hit(&root, "target");
    let action = renderer()
        .document_host_action_hit_rects(&root, area())
        .into_iter()
        .find(|hit| hit.action.action_id == "ui.link.open")
        .kuc_expect("link action hit");

    assert_eq!(FRACTIONAL_HEIGHT, node.rect.height);
    assert_eq!(HEADING_LINE_BOX.ceil() as usize, action.rect.height);
}

fn renderer() -> UiTreeCanvasRenderer {
    UiTreeCanvasRenderer::with_document_typography(
        ThemeSnapshot::dark(),
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(
                BODY_FONT_SIZE,
                BODY_LINE_BOX,
                BODY_BASELINE,
            ))
            .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(
                HEADING_FONT_SIZE,
                HEADING_LINE_BOX,
                HEADING_BASELINE,
            )),
    )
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

fn node_hit(root: &UiNode, target: &str) -> UiTreeNodeHit {
    renderer()
        .document_node_hit_rects(root, area())
        .into_iter()
        .find(|hit| hit.node_id.as_str() == target)
        .kuc_expect("target node hit")
}

#[path = "ui_tree_canvas_hit_fractional_bounds_tests/bounds_fractional_action.rs"]
mod bounds_fractional_action;
use bounds_fractional_action::heading;
