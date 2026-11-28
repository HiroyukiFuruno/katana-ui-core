use super::super::canvas::Canvas;
use super::super::text::{RichTextLineSpan, RichTextStyle, TextRenderer};
use super::super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use super::super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;
use super::super::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::render_model::UiNode;

#[path = "ui_tree_canvas_text_lines_decoration.rs"]
mod line_decoration;
#[path = "ui_tree_canvas_text_line_spans.rs"]
mod span_draw;
#[path = "ui_tree_canvas_text_span_style.rs"]
mod span_style;
#[path = "ui_tree_canvas_text_wrap.rs"]
mod text_wrap;
#[path = "ui_tree_canvas_text_wrap_state.rs"]
mod wrap_state;

use crate::visual::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_rich_text_style, span_visible_part_bounds,
};
pub(super) use line_decoration::underline_y_offset;
use span_draw::draw_span_line;
use text_wrap::UiTreeTextWrap;

const STRIKETHROUGH_LINE_THICKNESS: usize = 1;
const UNDERLINE_LINE_THICKNESS: usize = 1;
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
    pub(super) fn draw_plain(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        origin_x: usize,
        x: usize,
        y: usize,
    ) {
        for (index, line) in UiTreeTextWrap::plain_lines(
            context.renderer,
            context.node,
            x,
            context.area,
            context.metrics,
        )
        .iter()
        .enumerate()
        {
            let Some(line_y) = visible_line_y(index, y, context.area, context.metrics) else {
                continue;
            };
            let color = UiTreeTextRoleRenderer::line_color(context.node, context.palette, index);
            let bold = UiTreeTextRoleRenderer::line_bold(context.node, index);
            let style = RichTextStyle::new(context.metrics.font_size, color)
                .bold(bold)
                .raster_vertical_scale(context.metrics.raster_vertical_scale);
            let width = if bold {
                context.renderer.measure_width_rich(line, style)
            } else {
                context
                    .renderer
                    .measure_width(line, context.metrics.font_size)
            }
            .max(1);
            let line_x = UiTreeTextRoleRenderer::line_x(
                context.node,
                origin_x,
                x,
                context.area,
                width,
                index,
            );
            context
                .renderer
                .draw_signed_styled(canvas, line, line_x, line_y, style);
        }
    }

    pub(super) fn draw_spans(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        x: usize,
        y: usize,
    ) {
        let lines = UiTreeTextWrap::span_lines(
            SpanTextRenderers::new(context.renderer, context.code_renderer),
            context.node,
            x,
            context.area,
            context.metrics,
        );
        let preserve_whitespace = preserves_whitespace(context.node);
        let renderers = SpanTextRenderers::new(context.renderer, context.code_renderer);
        for (line_index, line) in lines.iter().enumerate() {
            let Some(cursor_y) = visible_line_y(line_index, y, context.area, context.metrics)
            else {
                continue;
            };
            draw_span_line(
                canvas,
                context,
                renderers,
                line,
                x,
                line_index,
                cursor_y,
                preserve_whitespace,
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

fn canvas_x(x: isize) -> Option<usize> {
    usize::try_from(x).ok()
}

fn visible_line_y(
    line_index: usize,
    y: usize,
    area: UiTreeRenderArea,
    metrics: UiTreeTextMetrics,
) -> Option<usize> {
    let line_top = line_index.saturating_mul(metrics.line_height);
    let line_bottom = line_top.saturating_add(metrics.line_height);
    let scroll_y = area.scroll_y.round().max(0.0) as usize;
    let viewport_bottom = scroll_y.saturating_add(area.height);
    if line_bottom <= scroll_y {
        return None;
    }
    if line_top >= viewport_bottom {
        return None;
    }
    Some(y.saturating_add(line_top.saturating_sub(scroll_y)))
}

const fn underline_line_thickness() -> usize {
    UNDERLINE_LINE_THICKNESS
}

fn rich_line_span(
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    span: &katana_ui_core::render_model::UiTextSpan,
    color: u32,
) -> RichTextLineSpan {
    renderers.for_span(span).rich_line_span(
        span.text.clone(),
        span_rich_text_style(span, context.metrics, color),
    )
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines_tests.rs"]
mod tests;
