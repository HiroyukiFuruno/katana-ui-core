use super::{
    Canvas, RasterRun, RichTextLineSpan, SpanBackground, SpanLineDrawInput, SpanTextRenderers,
    TextDecorationLine, UiTextSpan, UiTreeTextLineContext, WrappedTextLine, decoration_y,
    draw_span_background, push_span_geometry, raster_baseline, record_empty_line_if_needed,
    span_part_width, visual_span_positions,
};

pub(in super::super) fn collect_span_geometry(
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

pub(super) fn collect_unpositioned_geometry(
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

pub(in super::super) fn draw_span_line_artifacts(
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

pub(super) fn draw_span_backgrounds(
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

pub(super) fn draw_selection_line(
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
