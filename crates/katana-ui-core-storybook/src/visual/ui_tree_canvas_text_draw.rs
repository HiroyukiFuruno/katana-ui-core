use super::super::canvas::Canvas;
use super::super::text::TextRenderer;
use super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use super::super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;
use super::super::ui_tree_canvas_types::UiTreeRenderArea;
use super::text_lines::{UiTreeTextLineContext, UiTreeTextLines};
use super::{UiTreeTextContext, text_advance_height, text_clip_width};
use katana_ui_core::render_model::UiNode;

const TEXT_CLIP_VERTICAL_GUARD_RATIO: f32 = 0.35;

pub(super) struct UiTreeTextDrawGeometry<'a> {
    pub(super) x: usize,
    pub(super) content_x: usize,
    pub(super) y: &'a mut usize,
    pub(super) area: UiTreeRenderArea,
    pub(super) requested_height: usize,
}

pub(super) fn draw_text_node(
    canvas: &mut Canvas,
    context: UiTreeTextContext<'_>,
    node: &UiNode,
    renderer: &TextRenderer,
    metrics: &mut UiTreeTextMetrics,
    geometry: UiTreeTextDrawGeometry<'_>,
) {
    let UiTreeTextDrawGeometry {
        x,
        content_x,
        y,
        area,
        requested_height,
    } = geometry;
    let line_count =
        UiTreeTextLines::line_count(renderer, context.code_text, node, content_x, area, *metrics);
    update_background_height(metrics, requested_height, line_count);
    UiTreeTextRoleRenderer::draw_background(canvas, node, x, *y, area, context.palette, *metrics);
    draw_text_content(
        canvas,
        context,
        node,
        content_x,
        *y,
        area,
        renderer,
        *metrics,
        text_clip_height(requested_height, line_count, *metrics),
    );
    *y = y.saturating_add(text_advance_height(requested_height, line_count, *metrics));
}

fn update_background_height(
    metrics: &mut UiTreeTextMetrics,
    requested_height: usize,
    line_count: usize,
) {
    if requested_height > 0 {
        metrics.background_height = requested_height;
    } else {
        metrics.background_height = metrics
            .background_height
            .max(line_count.saturating_mul(metrics.line_height));
    }
}

fn draw_text_content(
    canvas: &mut Canvas,
    context: UiTreeTextContext<'_>,
    node: &UiNode,
    content_x: usize,
    y: usize,
    area: UiTreeRenderArea,
    renderer: &TextRenderer,
    metrics: UiTreeTextMetrics,
    clip_height: usize,
) {
    let line_context = UiTreeTextLineContext {
        renderer,
        code_renderer: context.code_text,
        node,
        area,
        palette: context.palette,
        metrics: draw_metrics_for_node(node, metrics),
    };
    let text_y = y.saturating_add(metrics.top_margin);
    let clip_width = text_clip_width(node, area, content_x);
    canvas.with_clip(content_x, y, clip_width, clip_height, &mut |canvas| {
        if node.props().text.spans.is_empty() {
            UiTreeTextLines::draw_plain(canvas, line_context, content_x, content_x, text_y);
        } else {
            UiTreeTextLines::draw_spans(canvas, line_context, content_x, text_y);
        }
    });
}

fn draw_metrics_for_node(_node: &UiNode, metrics: UiTreeTextMetrics) -> UiTreeTextMetrics {
    metrics
}

pub(super) fn text_clip_height(
    requested_height: usize,
    line_count: usize,
    metrics: UiTreeTextMetrics,
) -> usize {
    let line_height = metrics.top_margin.saturating_add(
        line_count
            .saturating_mul(metrics.line_height)
            .saturating_add(text_clip_guard(metrics)),
    );
    if requested_height > 0 {
        return requested_height.max(line_height);
    }
    metrics.background_height.max(line_height)
}

fn text_clip_guard(metrics: UiTreeTextMetrics) -> usize {
    (metrics.font_size * TEXT_CLIP_VERTICAL_GUARD_RATIO)
        .ceil()
        .max(0.0) as usize
}
