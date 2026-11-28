use super::super::canvas::Canvas;
use super::super::canvas_text_selection_visual_line::resolve_text_selection_line_id;
use super::super::text::{RichTextLineSpan, TextRenderer};
use super::super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use super::super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;
use super::super::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};
use std::borrow::Cow;

#[path = "ui_tree_canvas_text_lines_bidi_context.rs"]
mod bidi_context;
#[path = "ui_tree_canvas_text_lines_draw.rs"]
mod draw;
#[path = "ui_tree_canvas_text_lines_decoration.rs"]
mod line_decoration;
#[path = "ui_tree_canvas_text_lines_plain.rs"]
mod plain;
#[path = "ui_tree_canvas_text_lines_raster_run_draw.rs"]
mod raster_run_draw;
#[path = "ui_tree_canvas_text_lines_raster_runs.rs"]
mod raster_runs;
#[path = "ui_tree_canvas_text_lines_rich_span.rs"]
mod rich_span;
#[path = "ui_tree_canvas_text_lines_span_geometry.rs"]
mod span_geometry;
#[path = "ui_tree_canvas_text_span_style.rs"]
mod span_style;
#[path = "ui_tree_canvas_text_wrap.rs"]
pub(in crate::raster_host) mod text_wrap;
#[path = "ui_tree_canvas_text_wrap_state.rs"]
mod wrap_state;

use crate::raster_host::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_line_width, span_part_width,
    span_visible_part_bounds, span_visible_part_bounds_with_edges,
};
use draw::{SpanLineDrawInput, collect_span_geometry, draw_span_line_artifacts};
pub(super) use line_decoration::underline_y_offset;
use line_decoration::{TextDecorationLine, decoration_y};
use plain::draw_plain_at_logical_y as draw_plain_lines_at_logical_y;
use raster_run_draw::RasterRun;
pub(in crate::raster_host) use raster_runs::{PositionedSpan, visual_span_positions};
use rich_span::rich_line_span;
use span_geometry::push_span_geometry;
use span_style::{draw_span_background, span_color};
use text_wrap::UiTreeTextWrap;
use wrap_state::WrappedTextLine;

const UNDERLINE_HEIGHT_BOTTOM_PADDING: usize = 3;

pub(super) struct UiTreeTextLines;

#[derive(Clone, Copy)]
pub(super) struct UiTreeTextLineContext<'a> {
    pub(super) renderer: &'a TextRenderer,
    pub(super) code_renderer: &'a TextRenderer,
    pub(super) node: &'a UiNode,
    pub(super) area: UiTreeRenderArea,
    pub(super) palette: UiTreeCanvasPalette,
    pub(super) metrics: UiTreeTextMetrics,
}

impl UiTreeTextLines {
    #[cfg(test)]
    pub(super) fn draw_plain(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        origin_x: usize,
        x: usize,
        y: usize,
    ) {
        Self::draw_plain_at_logical_y(canvas, context, origin_x, x, y as f32);
    }

    pub(super) fn draw_plain_at_logical_y(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        origin_x: usize,
        x: usize,
        y: f32,
    ) {
        draw_plain_lines_at_logical_y(canvas, context, origin_x, x, y);
    }

    #[cfg(test)]
    pub(super) fn draw_spans(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        x: usize,
        y: usize,
    ) {
        Self::draw_spans_at_logical_y(canvas, context, x, y as f32);
    }

    pub(super) fn draw_spans_at_logical_y(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        x: usize,
        y: f32,
    ) {
        let lines = UiTreeTextWrap::span_lines_with_metadata(
            SpanTextRenderers::new(context.renderer, context.code_renderer),
            context.node,
            x,
            context.area,
            context.metrics,
        );
        let preserve_whitespace = preserves_whitespace(context.node);
        let renderers = SpanTextRenderers::new(context.renderer, context.code_renderer);
        let mut logical_line = None;
        for (line_index, line) in lines.iter().enumerate() {
            let logical_line_id =
                resolve_text_selection_line_id(&mut logical_line, line.separator_is_explicit);
            draw_span_line(
                canvas,
                context,
                x,
                y,
                renderers,
                preserve_whitespace,
                line_index,
                line,
                logical_line_id,
            );
        }
    }

    pub(super) fn line_count(
        renderer: &TextRenderer,
        code_renderer: &TextRenderer,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> usize {
        if node.props().text.spans.is_empty() {
            return UiTreeTextWrap::plain_lines(renderer, node, x, area, metrics)
                .len()
                .max(1);
        }
        UiTreeTextWrap::span_lines(
            SpanTextRenderers::new(renderer, code_renderer),
            node,
            x,
            area,
            metrics,
        )
        .len()
        .max(1)
    }
}

fn draw_span_line(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    x: usize,
    y: f32,
    renderers: SpanTextRenderers<'_>,
    preserve_whitespace: bool,
    line_index: usize,
    line: &WrappedTextLine<Vec<UiTextSpan>>,
    logical_line_id: u64,
) {
    let Some(line_box_top) = visible_line_y(line_index, y, context.area, context.metrics) else {
        return;
    };
    let render_line = rendered_line(context, line_index, line);
    let line_x = rendered_line_x(
        context,
        x,
        renderers,
        preserve_whitespace,
        &render_line,
        line_index,
    );
    let (rich_line, span_backgrounds, decorations) = span_line_artifacts(
        context,
        renderers,
        preserve_whitespace,
        &render_line,
        line_x,
    );
    draw_span_line_artifacts(
        canvas,
        context,
        SpanLineDrawInput {
            line,
            logical_line_id,
            line_box_top,
            line_x,
            render_line: &render_line,
            rich_line: &rich_line,
            backgrounds: span_backgrounds,
            decorations,
        },
    );
}

fn rendered_line<'a>(
    context: UiTreeTextLineContext<'_>,
    line_index: usize,
    line: &'a WrappedTextLine<Vec<UiTextSpan>>,
) -> Cow<'a, [UiTextSpan]> {
    if UiTreeTextRoleRenderer::line_bold(context.node, line_index) {
        Cow::Owned(line.content.iter().cloned().map(force_span_bold).collect())
    } else {
        Cow::Borrowed(line.content.as_slice())
    }
}

fn rendered_line_x(
    context: UiTreeTextLineContext<'_>,
    x: usize,
    renderers: SpanTextRenderers<'_>,
    preserve_whitespace: bool,
    render_line: &[UiTextSpan],
    line_index: usize,
) -> isize {
    let line_width = span_line_width(renderers, render_line, context.metrics, preserve_whitespace);
    UiTreeTextRoleRenderer::line_x(context.node, x, x, context.area, line_width, line_index)
}

type SpanBackground = (usize, usize, UiTextSpanStyle);

fn span_line_artifacts(
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    preserve_whitespace: bool,
    render_line: &[UiTextSpan],
    line_x: isize,
) -> (
    Vec<RichTextLineSpan>,
    Vec<SpanBackground>,
    Vec<TextDecorationLine>,
) {
    let rich_line = render_line
        .iter()
        .map(|span| rich_line_span(context, renderers, span, span_color(span, context.palette)))
        .collect();
    let mut span_backgrounds = Vec::with_capacity(render_line.len());
    let mut decorations = Vec::new();
    collect_span_geometry(
        &mut span_backgrounds,
        &mut decorations,
        context,
        renderers,
        preserve_whitespace,
        render_line,
        line_x,
    );
    (rich_line, span_backgrounds, decorations)
}

fn force_span_bold(mut span: UiTextSpan) -> UiTextSpan {
    span.style.bold = true;
    span
}

fn canvas_x(x: isize) -> Option<usize> {
    usize::try_from(x).ok()
}

pub(in crate::raster_host) fn visible_line_y(
    line_index: usize,
    y: f32,
    area: UiTreeRenderArea,
    metrics: UiTreeTextMetrics,
) -> Option<f32> {
    let line_top = line_index as f32 * metrics.line_box_height;
    let line_bottom = line_top + metrics.line_box_height;
    let scroll_y = area.scroll_y.max(0.0);
    let viewport_bottom = scroll_y + area.height as f32;
    if line_bottom <= scroll_y {
        return None;
    }
    if line_top >= viewport_bottom {
        return None;
    }
    Some(y + (line_top - scroll_y).max(0.0))
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines_tests.rs"]
mod tests;

#[cfg(test)]
mod legacy_fractional_origin_tests {
    use super::{UiTreeTextLineContext, UiTreeTextLines};
    use crate::raster_host::canvas::Canvas;
    use crate::raster_host::text::TextRenderer;
    use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;
    use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
    use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;
    use katana_ui_core::atom::Text;
    use katana_ui_core::facade::UiCoreFacade;
    use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};
    use katana_ui_core::theme::ThemeSnapshot;

    const WIDTH: usize = 160;
    const HEIGHT: usize = 120;
    const TEST_BACKGROUND: u32 = 0x151515;
    const CURRENT_HIGHLIGHT_BACKGROUND: u32 = 0x654100;

    #[test]
    fn legacy_rich_text_keeps_fractional_origin_until_scaled_draw() {
        let (renderer, node, area, palette, metrics) = fractional_rich_text_context();
        let integer = render_fractional_rich_text(&renderer, &node, area, palette, metrics, 31.0);
        let fractional =
            render_fractional_rich_text(&renderer, &node, area, palette, metrics, 31.5);

        assert_eq!(first_glyph_row(&integer) + 1, first_glyph_row(&fractional));
    }

    fn fractional_rich_text_context() -> (
        TextRenderer,
        UiNode,
        UiTreeRenderArea,
        UiTreeCanvasPalette,
        UiTreeTextMetrics,
    ) {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let node: UiNode = Text::new("Current")
            .text_role("body")
            .text_spans(vec![UiTextSpan {
                text: "Current".into(),
                style: UiTextSpanStyle {
                    current_highlight: true,
                    color_rgba: [255, 0, 0, 255],
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            }])
            .into();
        let metrics = UiTreeTextMetrics::for_node(&node);
        assert!(metrics.baseline_from_line_box_top.is_none());
        let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: WIDTH,
            height: HEIGHT,
            scroll_y: 0.0,
        };
        (renderer, node, area, palette, metrics)
    }

    fn render_fractional_rich_text(
        renderer: &TextRenderer,
        node: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        metrics: UiTreeTextMetrics,
        y: f32,
    ) -> Canvas {
        let mut canvas = Canvas::new_scaled(WIDTH, HEIGHT, 2.0, TEST_BACKGROUND);
        UiTreeTextLines::draw_spans_at_logical_y(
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
            y,
        );
        canvas
    }

    fn first_glyph_row(canvas: &Canvas) -> usize {
        (0..canvas.height())
            .find(|row| {
                (0..canvas.width()).any(|column| {
                    let pixel = canvas.pixels()[row * canvas.width() + column];
                    pixel != TEST_BACKGROUND && pixel != CURRENT_HIGHLIGHT_BACKGROUND
                })
            })
            .expect("rich text glyphs should be visible")
    }
}
