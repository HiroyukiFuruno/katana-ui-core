const TEXT_AREA_WIDTH: usize = 320;
const TEXT_AREA_HEIGHT: usize = 220;
use super::text_draw::text_clip_height;
use super::{
    UiTreeRenderArea, UiTreeTextContext, UiTreeTextMetrics, UiTreeTextRenderer, renderer_for_role,
};
use crate::test_assert::KucTestExpect;
use crate::visual::canvas::Canvas;
use crate::visual::text::TextRenderer;
use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::visual::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;
use katana_ui_core::atom::Text;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiCommonProps, UiDimension, UiEdgeInsets, UiNode};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn explicit_document_height_does_not_clip_taller_raster_line() {
    let metrics = UiTreeTextMetrics {
        font_size: 24.79,
        line_height: 36,
        top_margin: 0,
        background_height: 34,
        highlight_height: 34,
        underline_offset: 30,
        strikethrough_offset: 17,
        raster_vertical_scale: 1.0,
    };

    assert_eq!(45, text_clip_height(34, 1, metrics));
}

#[test]
fn explicit_document_height_includes_top_margin_in_clip_height() {
    let metrics = UiTreeTextMetrics {
        font_size: 19.83,
        line_height: 34,
        top_margin: 29,
        background_height: 34,
        highlight_height: 5,
        underline_offset: 24,
        strikethrough_offset: 14,
        raster_vertical_scale: 1.0,
    };

    assert_eq!(70, text_clip_height(47, 1, metrics));
}

#[test]
fn table_measurement_expands_past_underestimated_viewer_height() {
    let context = text_context();
    let node = table_node_with_height(80);
    let area = render_area();

    let height = UiTreeTextRenderer::measure_node_height(context, &node, 56, area);

    assert_eq!(132, height);
}

#[test]
fn table_draw_advances_past_underestimated_viewer_height() {
    let context = text_context();
    let node = table_node_with_height(80);
    let area = render_area();
    let mut canvas = Canvas::new(TEXT_AREA_WIDTH, TEXT_AREA_HEIGHT, 0xffffff);
    let mut y = 12;

    UiTreeTextRenderer::draw_node(&mut canvas, context, &node, 56, &mut y, area);

    assert_eq!(144, y);
}

#[test]
fn text_node_left_margin_moves_rendered_ink_origin() {
    let context = text_context();
    let node = Text::new("Margin")
        .common(UiCommonProps::default().margin(UiEdgeInsets {
            left: UiDimension::Px(40),
            ..UiEdgeInsets::default()
        }))
        .into();
    let area = render_area();
    let mut canvas = Canvas::new(320, 120, 0xffffff);
    let mut y = 12;

    UiTreeTextRenderer::draw_node(&mut canvas, context, &node, 56, &mut y, area);

    let (min_x, _) = horizontal_non_background_bounds(&canvas, 0xffffff).kuc_unwrap();
    assert!(
        min_x >= 96,
        "text ink must start after the 40px left margin: min_x={min_x}"
    );
}

#[test]
fn text_role_selects_body_export_and_code_renderers() {
    let context = text_context();

    assert!(std::ptr::eq(
        context.text,
        renderer_for_role(context.text, context.export_text, context.code_text, "body")
    ));
    assert!(std::ptr::eq(
        context.export_text,
        renderer_for_role(
            context.text,
            context.export_text,
            context.code_text,
            "document-export-body"
        )
    ));
    for role in ["code", "document-code"] {
        assert!(std::ptr::eq(
            context.code_text,
            renderer_for_role(context.text, context.export_text, context.code_text, role)
        ));
    }
}

fn text_context() -> UiTreeTextContext<'static> {
    let facade = Box::leak(Box::new(UiCoreFacade::default()));
    let text = Box::leak(Box::new(TextRenderer::load(facade, "body")));
    let export_text = Box::leak(Box::new(TextRenderer::load(facade, "body")));
    let code_text = Box::leak(Box::new(TextRenderer::load(facade, "code")));
    UiTreeTextContext {
        text,
        export_text,
        code_text,
        palette: UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light()),
        typography: UiTreeDocumentTypography::default(),
    }
}

fn table_node_with_height(height: u16) -> UiNode {
    let node: UiNode = Text::new("Header\nTable after list")
        .text_role("table")
        .into();
    node.height(UiDimension::Px(height))
}

fn render_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: TEXT_AREA_WIDTH,
        height: TEXT_AREA_HEIGHT,
        scroll_y: 0.0,
    }
}

fn horizontal_non_background_bounds(canvas: &Canvas, background: u32) -> Option<(usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        if *pixel == background {
            continue;
        }
        let x = index % canvas.width();
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    (min_x <= max_x).then_some((min_x, max_x))
}
