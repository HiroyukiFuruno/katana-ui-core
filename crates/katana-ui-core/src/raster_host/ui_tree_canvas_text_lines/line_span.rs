use super::{
    Canvas, Cow, SpanLineDrawInput, SpanTextRenderers, TextRenderer, UiNode, UiTextSpan,
    UiTreeRenderArea, UiTreeTextLineContext, UiTreeTextLines, UiTreeTextMetrics,
    UiTreeTextRoleRenderer, UiTreeTextWrap, WrappedTextLine, draw_plain_lines_at_logical_y,
    draw_span_line_artifacts, preserves_whitespace, rendered_line_x,
    resolve_text_selection_line_id, span_line_artifacts, visible_line_y,
};

impl UiTreeTextLines {
    #[cfg(test)]
    pub(in super::super) fn draw_plain(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        origin_x: usize,
        x: usize,
        y: usize,
    ) {
        Self::draw_plain_at_logical_y(canvas, context, origin_x, x, y as f32);
    }

    pub(in super::super) fn draw_plain_at_logical_y(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        origin_x: usize,
        x: usize,
        y: f32,
    ) {
        draw_plain_lines_at_logical_y(canvas, context, origin_x, x, y);
    }

    #[cfg(test)]
    pub(in super::super) fn draw_spans(
        canvas: &mut Canvas,
        context: UiTreeTextLineContext<'_>,
        x: usize,
        y: usize,
    ) {
        Self::draw_spans_at_logical_y(canvas, context, x, y as f32);
    }

    pub(in super::super) fn draw_spans_at_logical_y(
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

    pub(in super::super) fn line_count(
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

pub(super) fn draw_span_line(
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

pub(super) fn rendered_line<'a>(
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

pub(super) fn force_span_bold(mut span: UiTextSpan) -> UiTextSpan {
    span.style.bold = true;
    span
}
