use super::*;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;

use crate::raster_host::ui_tree_canvas_types::UiTreeHostActionHit;

use crate::raster_host::{
    UiTreeDocumentTypography as UiTreeDocumentTypographyOverrides, UiTreeTextRoleBaselineTypography,
};

use crate::test_assert::KucTestExpect;

use katana_ui_core::render_model::{UiCommonProps, UiDimension, UiTextWrapMode};

const CLIPPED_VIEWPORT_WIDTH: u32 = 120;

const CLIPPED_VIEWPORT_HEIGHT: u32 = 34;

const CLIPPED_OFFSET_Y: u32 = 34;

const CLIPPED_CONTENT_HEIGHT: u32 = 102;

const CLIPPED_AREA_X: usize = 7;

const CLIPPED_AREA_Y: usize = 11;

#[test]
fn wrapped_link_hit_drops_lower_line_outside_explicit_height() {
    let root = UiNode::from(
        Text::new("A very long docs")
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .common(UiCommonProps::default().height(UiDimension::Px(1)))
            .text_spans(vec![
                UiTextSpan::plain("A very long "),
                UiTextSpan {
                    text: "docs".to_string(),
                    style: Default::default(),
                    link_target: "https://example.test/docs".to_string(),
                },
            ]),
    );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 120,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert!(
        hits.is_empty(),
        "the second line lies outside explicit height=1"
    );
}

#[test]
fn wrapped_link_hit_floors_fractional_body_cursor_like_draw_origin() {
    let document_typography = UiTreeDocumentTypographyOverrides::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5));
    let typography = UiTreeDocumentTypography::from_theme_with_document_typography(
        &ThemeSnapshot::light(),
        document_typography,
    );
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(UiNode::from(
            Text::new("first paragraph").text_role("paragraph"),
        ))
        .child(UiNode::from(
            Text::new("docs")
                .text_role("paragraph")
                .text_spans(vec![UiTextSpan {
                    text: "docs".to_string(),
                    style: Default::default(),
                    link_target: "https://example.test/docs".to_string(),
                }]),
        ));
    let facade = UiCoreFacade::default();
    let text = TextRenderer::load(&facade, facade.default_font_role());
    let export_text = TextRenderer::load(&facade, facade.default_font_role());
    let code_text = TextRenderer::load(&facade, "code");

    let hits = UiTreeHostActionHitCollector::collect_with_renderers(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 320,
            height: 120,
            scroll_y: 0.0,
        },
        &text,
        &export_text,
        &code_text,
        typography,
    );

    assert_eq!(1, hits.len());
    assert_eq!(31, hits[0].rect.y, "floor(31.5) is the draw origin");
    assert_eq!(32, hits[0].rect.height, "ceil(31.5) is the line hit height");
}

#[path = "ui_tree_canvas_hit_wrapped_link_tests/link_wrapped_hit.rs"]
mod link_wrapped_hit;
