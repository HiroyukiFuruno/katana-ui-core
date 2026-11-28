use super::span_style::span_color;
use super::{UiTreeTextLineContext, UiTreeTextLines};
use crate::visual::canvas::Canvas;
use crate::visual::text::TextRenderer;
use crate::visual::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_part_width, span_visible_part_bounds,
    whitespace_width,
};
use crate::visual::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::visual::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::atom::Text;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiDimension, UiNode, UiTextSpan, UiTextSpanStyle};
use katana_ui_core::theme::{ColorToken, ThemeSnapshot};

const TEST_BACKGROUND: u32 = 0x151515;
const SPAN_TEST_CANVAS_WIDTH: usize = 320;
const SPAN_TEST_CANVAS_HEIGHT: usize = 120;
const SPAN_TEST_DRAW_Y: usize = 8;
const CLIPPED_VIEWPORT_HEIGHT: usize = 1;
const STRIKE_COLOR: u32 = 0xcc6633;
const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;
const CHANNEL_MASK: u32 = 0xff;

#[path = "ui_tree_canvas_text_lines_decoration_tests.rs"]
mod decoration_tests;
#[path = "ui_tree_canvas_text_lines_html_tests.rs"]
mod html_tests;
#[path = "ui_tree_canvas_text_lines_spacing_tests.rs"]
mod spacing_tests;
#[path = "ui_tree_canvas_text_lines_test_support.rs"]
mod support;
#[cfg(test)]
pub(super) use support::*;

#[test]
fn span_lines_cover_bold_and_clipped_rendering_paths() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("Important")
        .text_role("alert")
        .text_spans(vec![UiTextSpan::plain("Important")])
        .into();
    let metrics = UiTreeTextMetrics::for_node(&node);
    let palette = crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
        &ThemeSnapshot::dark(),
    );
    let canvas = draw_alert_span(&renderer, &node, palette, metrics, visible_area());
    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| *pixel != TEST_BACKGROUND),
        "bold alert span should draw visible pixels"
    );

    let clipped = draw_alert_span(&renderer, &node, palette, metrics, clipped_area(metrics));
    assert!(
        clipped
            .pixels()
            .iter()
            .all(|pixel| *pixel == TEST_BACKGROUND),
        "a fully clipped span line must not draw"
    );
}

fn draw_alert_span(
    renderer: &TextRenderer,
    node: &UiNode,
    palette: crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette,
    metrics: UiTreeTextMetrics,
    area: UiTreeRenderArea,
) -> Canvas {
    let mut canvas = Canvas::new(
        SPAN_TEST_CANVAS_WIDTH,
        SPAN_TEST_CANVAS_HEIGHT,
        TEST_BACKGROUND,
    );
    UiTreeTextLines::draw_spans(
        &mut canvas,
        UiTreeTextLineContext {
            renderer,
            code_renderer: renderer,
            node,
            area,
            palette,
            metrics,
        },
        0,
        SPAN_TEST_DRAW_Y,
    );
    canvas
}

fn visible_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: SPAN_TEST_CANVAS_WIDTH,
        height: SPAN_TEST_CANVAS_HEIGHT,
        scroll_y: 0.0,
    }
}

fn clipped_area(metrics: UiTreeTextMetrics) -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: SPAN_TEST_CANVAS_WIDTH,
        height: CLIPPED_VIEWPORT_HEIGHT,
        scroll_y: metrics.line_height as f32,
    }
}
