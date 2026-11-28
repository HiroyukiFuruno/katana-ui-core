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

pub(super) fn collect_span_geometry(
    backgrounds: &mut Vec<SpanBackground>,
    decorations: &mut Vec<TextDecorationLine>,
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    preserve_whitespace: bool,
    render_line: &[UiTextSpan],
    line_x: isize,
) {
    if let Some(positioned_spans) =
        visual_span_positions(renderers, render_line, context.metrics, line_x)
    {
        for positioned in positioned_spans {
            let visible_bounds =
                positioned.visible_part_bounds(renderers, context.metrics, preserve_whitespace);
            push_span_geometry(
                backgrounds,
                decorations,
                &positioned.span,
                positioned.x,
                positioned.width,
                Some(visible_bounds),
                context,
                renderers,
                preserve_whitespace,
            );
        }
        return;
    }
    collect_unpositioned_geometry(
        backgrounds,
        decorations,
        context,
        renderers,
        preserve_whitespace,
        render_line,
        line_x,
    );
}

fn collect_unpositioned_geometry(
    backgrounds: &mut Vec<SpanBackground>,
    decorations: &mut Vec<TextDecorationLine>,
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    preserve_whitespace: bool,
    render_line: &[UiTextSpan],
    line_x: isize,
) {
    let mut cursor_x = line_x;
    for span in render_line {
        let width = span_part_width(renderers, span, context.metrics, preserve_whitespace);
        push_span_geometry(
            backgrounds,
            decorations,
            span,
            cursor_x,
            width,
            None,
            context,
            renderers,
            preserve_whitespace,
        );
        cursor_x += width as isize;
    }
}

pub(super) fn draw_span_line_artifacts(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    input: SpanLineDrawInput<'_>,
) {
    let raster_baseline = raster_baseline(canvas, context, input.rich_line);
    draw_span_backgrounds(
        canvas,
        context,
        input.line_box_top,
        input.backgrounds,
        raster_baseline,
    );
    draw_selection_line(
        canvas,
        context,
        input.line,
        input.logical_line_id,
        input.line_box_top,
        input.line_x,
        input.render_line,
        input.rich_line,
    );
    for decoration in input.decorations {
        let y = decoration_y(
            input.line_box_top,
            context.metrics.baseline_from_line_box_top,
            raster_baseline,
            decoration.legacy_offset,
        );
        decoration.draw(canvas, y);
    }
}

fn draw_span_backgrounds(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    line_box_top: f32,
    backgrounds: Vec<SpanBackground>,
    raster_baseline: f32,
) {
    for (x, width, style) in backgrounds {
        draw_span_background(
            canvas,
            x,
            line_box_top,
            width,
            style,
            context.palette,
            context.metrics,
            raster_baseline,
        );
    }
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

fn draw_selection_line(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    line: &WrappedTextLine<Vec<UiTextSpan>>,
    logical_line_id: u64,
    line_box_top: f32,
    line_x: isize,
    render_line: &[UiTextSpan],
    rich_line: &[RichTextLineSpan],
) {
    let runs = RasterRun::for_line(context, render_line, rich_line, line_x);
    canvas.with_text_selection_line_id(
        logical_line_id,
        &line.separator_before,
        line.separator_is_explicit,
        |canvas| {
            record_empty_line_if_needed(canvas, context, render_line, line_x, line_box_top);
            for run in runs {
                run.draw(canvas, context.metrics, line_box_top);
            }
        },
    );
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
