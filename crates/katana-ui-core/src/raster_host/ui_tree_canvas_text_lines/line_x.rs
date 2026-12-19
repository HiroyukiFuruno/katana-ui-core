use super::{
    RichTextLineSpan, SpanBackground, SpanTextRenderers, TextDecorationLine, UiTextSpan,
    UiTreeRenderArea, UiTreeTextLineContext, UiTreeTextMetrics, UiTreeTextRoleRenderer,
    collect_span_geometry, rich_line_span, span_color, span_line_width,
};

pub(super) fn rendered_line_x(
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

pub(super) fn span_line_artifacts(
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

pub(super) fn canvas_x(x: isize) -> Option<usize> {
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
