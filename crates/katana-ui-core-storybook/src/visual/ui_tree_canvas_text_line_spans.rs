use super::line_decoration::{TextDecorationLine, underline_part_bounds};
use super::span_style::{draw_span_background, should_strikethrough, should_underline, span_color};
use super::{
    STRIKETHROUGH_LINE_THICKNESS, UiTreeTextLineContext, canvas_x, rich_line_span,
    underline_line_thickness, underline_y_offset,
};
use crate::visual::canvas::Canvas;
use crate::visual::text::RichTextLineSpan;
use crate::visual::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, span_line_width, span_part_width, span_visible_part_bounds,
};
use crate::visual::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;
use katana_ui_core::render_model::{UiNode, UiTextSpan};

pub(super) fn draw_span_line(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    line: &[UiTextSpan],
    x: usize,
    line_index: usize,
    cursor_y: usize,
    preserve_whitespace: bool,
) {
    let bold_line = force_line_bold(context.node, line_index, line);
    let render_line = bold_line.as_deref().unwrap_or(line);
    let line_width = span_line_width(renderers, render_line, context.metrics, preserve_whitespace);
    let line_x =
        UiTreeTextRoleRenderer::line_x(context.node, x, x, context.area, line_width, line_index);
    let (rich_line, decorations) = span_line_content(
        canvas,
        context,
        renderers,
        render_line,
        line_x,
        cursor_y,
        preserve_whitespace,
    );
    context
        .renderer
        .draw_rich_line_signed(canvas, &rich_line, line_x, cursor_y);
    for decoration in decorations {
        decoration.draw(canvas);
    }
}

fn force_line_bold(
    node: &UiNode,
    line_index: usize,
    line: &[UiTextSpan],
) -> Option<Vec<UiTextSpan>> {
    UiTreeTextRoleRenderer::line_bold(node, line_index)
        .then(|| line.iter().cloned().map(force_span_bold).collect())
}

fn span_line_content(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    spans: &[UiTextSpan],
    line_x: isize,
    cursor_y: usize,
    preserve_whitespace: bool,
) -> (Vec<RichTextLineSpan>, Vec<TextDecorationLine>) {
    let mut cursor_x = line_x;
    let mut rich_line = Vec::with_capacity(spans.len());
    let mut decorations = Vec::new();
    for span in spans {
        let width = span_part_width(renderers, span, context.metrics, preserve_whitespace);
        draw_span_part_background(canvas, context, span, cursor_x, cursor_y, width);
        let color = span_color(span, context.palette);
        rich_line.push(rich_line_span(context, renderers, span, color));
        append_span_decorations(
            &mut decorations,
            context,
            renderers,
            span,
            cursor_x,
            cursor_y,
            width,
            color,
            preserve_whitespace,
        );
        cursor_x += width as isize;
    }
    (rich_line, decorations)
}

fn draw_span_part_background(
    canvas: &mut Canvas,
    context: UiTreeTextLineContext<'_>,
    span: &UiTextSpan,
    cursor_x: isize,
    cursor_y: usize,
    width: usize,
) {
    if let Some(background_x) = canvas_x(cursor_x) {
        draw_span_background(
            canvas,
            background_x,
            cursor_y,
            width,
            span.style,
            context.palette,
            context.metrics,
        );
    }
}

fn append_span_decorations(
    decorations: &mut Vec<TextDecorationLine>,
    context: UiTreeTextLineContext<'_>,
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    cursor_x: isize,
    cursor_y: usize,
    width: usize,
    color: u32,
    preserve_whitespace: bool,
) {
    if should_underline(span) {
        let (x, width) = underline_part_bounds(
            renderers,
            span,
            context.metrics,
            preserve_whitespace,
            context.node,
            width,
        );
        decorations.push(TextDecorationLine {
            x: cursor_x.saturating_add(x as isize),
            y: cursor_y.saturating_add(underline_y_offset(context.metrics, context.node)),
            width,
            color,
            thickness: underline_line_thickness(),
        });
    }
    if should_strikethrough(span) {
        let (x, width) =
            span_visible_part_bounds(renderers, span, context.metrics, preserve_whitespace);
        decorations.push(TextDecorationLine {
            x: cursor_x.saturating_add(x as isize),
            y: cursor_y.saturating_add(context.metrics.strikethrough_offset),
            width,
            color,
            thickness: STRIKETHROUGH_LINE_THICKNESS,
        });
    }
}

fn force_span_bold(mut span: UiTextSpan) -> UiTextSpan {
    span.style.bold = true;
    span
}
