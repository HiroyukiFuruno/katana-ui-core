use super::*;

use crate::test_assert::KucTestExpect;

use katana_ui_core::atom::Divider;

#[test]
fn heading_without_border_suppresses_storybook_heading_underline() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(320, 96, palette.background);
    let heading = UiNode::new(UiNodeKind::Text, "Heading")
        .text(UiTextProps {
            role: "heading".to_string(),
            ..UiTextProps::default()
        })
        .height(UiDimension::Px(92));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &heading,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 320,
            height: 96,
            scroll_y: 0.0,
        },
    );

    assert_eq!(0, count_pixel(&canvas, palette.selection));
}

#[test]
fn divider_top_padding_offsets_rule_line_inside_block() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(160, 48, palette.background);
    let divider: UiNode = Divider::new("horizontal rule").into();
    let divider = divider
        .common(UiCommonProps::default().padding(UiEdgeInsets {
            top: UiDimension::Px(9),
            ..UiEdgeInsets::default()
        }))
        .width(UiDimension::Px(120))
        .height(UiDimension::Px(34))
        .border(UiBorder::solid(2, 0, "document.rule.border"));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &divider,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 160,
            height: 48,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.background), pixel_at(&canvas, 12, 25));
    assert_eq!(
        Some(palette.document_rule_border),
        pixel_at(&canvas, 12, 26)
    );
    assert_eq!(
        Some(palette.document_rule_border),
        pixel_at(&canvas, 12, 27)
    );
    assert_eq!(Some(palette.background), pixel_at(&canvas, 12, 28));
}

#[test]
fn document_code_common_props_draw_export_surface_box_and_padding() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(320, 96, palette.background);
    let code = UiNode::new(UiNodeKind::Text, "let x = 42;")
        .text(UiTextProps {
            role: "code".to_string(),
            ..UiTextProps::default()
        })
        .common(document_code_common(20))
        .height(UiDimension::Px(84));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &code,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 320,
            height: 96,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.background), pixel_at(&canvas, 0, 13));
    assert_eq!(Some(palette.muted_border), pixel_at(&canvas, 0, 14));
    assert_eq!(Some(palette.muted_border), pixel_at(&canvas, 0, 69));
    assert_eq!(Some(palette.code_background), pixel_at(&canvas, 2, 15));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 0, 70));
    assert_eq!(0, color_pixels_between_x(&canvas, palette.text, 0, 20));
    assert!(color_pixels_between_x(&canvas, palette.text, 24, 120) > 0);
}

#[path = "ui_tree_canvas_document_scroll_heading_tests/area_padded_scroll.rs"]
mod area_padded_scroll;
