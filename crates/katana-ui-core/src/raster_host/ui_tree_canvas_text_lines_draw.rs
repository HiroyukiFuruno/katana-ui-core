use super::{
    Canvas, RasterRun, RichTextLineSpan, SpanBackground, SpanTextRenderers, TextDecorationLine,
    UiTextSpan, UiTreeTextLineContext, WrappedTextLine, decoration_y, draw_span_background,
    push_span_geometry, span_part_width, visual_span_positions,
};

pub(super) struct SpanLineDrawInput<'a> {
    pub(super) line: &'a WrappedTextLine<Vec<UiTextSpan>>,
    pub(super) logical_line_id: u64,
    pub(super) line_box_top: f32,
    pub(super) line_x: isize,
    pub(super) render_line: &'a [UiTextSpan],
    pub(super) rich_line: &'a [RichTextLineSpan],
    pub(super) backgrounds: Vec<SpanBackground>,
    pub(super) decorations: Vec<TextDecorationLine>,
}

fn raster_baseline(
    canvas: &Canvas,
    context: UiTreeTextLineContext<'_>,
    rich_line: &[RichTextLineSpan],
) -> f32 {
    context
        .metrics
        .baseline_from_line_box_top
        .map(|_| {
            context.renderer.rich_line_raster_baseline(
                rich_line,
                context.metrics.line_box_height,
                canvas.scale_factor(),
            )
        })
        .unwrap_or_default()
}

fn record_empty_line_if_needed(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    render_line: &[UiTextSpan],
    line_x: isize,
    line_box_top: f32,
) {
    if render_line.iter().all(|span| span.text.is_empty())
        && context
            .node
            .props()
            .text
            .spans
            .iter()
            .any(|span| !span.text.is_empty())
    {
        canvas.record_empty_text_selection_line(
            line_x.max(0) as usize,
            line_box_top.max(0.0).floor() as usize,
            context.metrics.line_box_height.ceil() as usize,
        );
    }
}

#[path = "ui_tree_canvas_text_lines_draw/span_draw_collect.rs"]
mod span_draw_collect;
pub(super) use span_draw_collect::{collect_span_geometry, draw_span_line_artifacts};
