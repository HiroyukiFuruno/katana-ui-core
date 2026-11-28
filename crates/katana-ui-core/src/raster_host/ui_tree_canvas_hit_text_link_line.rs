use super::{
    LinkHitContext, SourceSpanCursor, SpanTextRenderers, UiHostActionPlan, UiNode, UiTextSpan,
    UiTreeHostActionHit, UiTreeHostActionHitCollector, UiTreeTextMetrics, UiTreeTextRoleRenderer,
    push_link_hit,
};
use crate::raster_host::ui_tree_canvas_text::text_lines::{
    PositionedSpan, visible_line_y, visual_span_positions,
};
use crate::raster_host::ui_tree_canvas_text_line_width::span_line_width;

#[derive(Clone, Copy)]
pub(super) struct TextLinkLineContext<'a> {
    pub(super) node: &'a UiNode,
    pub(super) x: usize,
    pub(super) logical_y: f32,
    pub(super) height: usize,
    pub(super) cursor: crate::render_model::UiCursor,
    pub(super) metrics: UiTreeTextMetrics,
    pub(super) renderers: SpanTextRenderers<'a>,
    pub(super) preserve_whitespace: bool,
    pub(super) source_actions: &'a [Option<UiHostActionPlan>],
}

struct TextLinkHitCollection<'a> {
    line: &'a [UiTextSpan],
    source_indices: Vec<Option<usize>>,
    line_x: isize,
    line_y: usize,
    line_height: usize,
    context: TextLinkLineContext<'a>,
}

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn collect_text_link_line(
        &self,
        context: TextLinkLineContext<'_>,
        line_index: usize,
        line: &[UiTextSpan],
        source_spans: &mut SourceSpanCursor<'_>,
        link_hits: &mut Vec<UiTreeHostActionHit>,
    ) {
        let line_source_indices = source_span_indices(line, source_spans);
        let line_width = text_line_width(&context, line);
        let Some((line_x, line_y, line_height)) = self.text_link_line_geometry(
            context.node,
            context.x,
            context.logical_y,
            context.height,
            line_index,
            line_width,
            context.metrics,
        ) else {
            return;
        };
        let collection = TextLinkHitCollection {
            line,
            source_indices: line_source_indices,
            line_x,
            line_y,
            line_height,
            context,
        };
        if let Some(positioned_spans) = visual_span_positions(
            collection.context.renderers,
            collection.line,
            collection.context.metrics,
            collection.line_x,
        ) {
            self.collect_positioned_line_hits(collection, positioned_spans, link_hits);
        } else {
            self.collect_fallback_line_hits(collection, link_hits);
        }
    }

    fn text_link_line_geometry(
        &self,
        node: &UiNode,
        x: usize,
        logical_y: f32,
        height: usize,
        line_index: usize,
        line_width: usize,
        metrics: UiTreeTextMetrics,
    ) -> Option<(isize, usize, usize)> {
        let line_x = UiTreeTextRoleRenderer::line_x(node, x, x, self.area, line_width, line_index);
        let line_y = if self.scroll_clip == super::super::ScrollHitClip::Document {
            logical_y + line_index as f32 * metrics.line_box_height
        } else {
            visible_line_y(line_index, logical_y, self.area, metrics)?
        };
        let y = (line_y + metrics.top_margin as f32).floor().max(0.0) as usize;
        let offset = (metrics.top_margin as f32 + line_index as f32 * metrics.line_box_height)
            .floor()
            .max(0.0) as usize;
        let line_height =
            (metrics.line_box_height.ceil() as usize).min(height.saturating_sub(offset));
        (line_height > 0).then_some((line_x, y, line_height))
    }

    fn collect_positioned_line_hits(
        &self,
        collection: TextLinkHitCollection<'_>,
        positioned_spans: Vec<PositionedSpan>,
        link_hits: &mut Vec<UiTreeHostActionHit>,
    ) {
        for positioned in positioned_spans {
            let source_index = collection
                .source_indices
                .get(positioned.line_span_index)
                .copied()
                .flatten();
            let visible_bounds = positioned.visible_part_bounds(
                collection.context.renderers,
                collection.context.metrics,
                collection.context.preserve_whitespace,
            );
            push_link_hit(
                LinkHitContext {
                    source_actions: collection.context.source_actions,
                    renderers: collection.context.renderers,
                    metrics: collection.context.metrics,
                    preserve_whitespace: collection.context.preserve_whitespace,
                    cursor: collection.context.cursor,
                    line_y: collection.line_y,
                    line_height: collection.line_height,
                    height: collection.context.height,
                },
                link_hits,
                &positioned.span,
                source_index,
                positioned.x,
                Some(visible_bounds),
            );
        }
    }

    fn collect_fallback_line_hits(
        &self,
        collection: TextLinkHitCollection<'_>,
        link_hits: &mut Vec<UiTreeHostActionHit>,
    ) {
        let mut span_x = collection.line_x;
        for (span, source_index) in collection.line.iter().zip(collection.source_indices) {
            push_link_hit(
                LinkHitContext {
                    source_actions: collection.context.source_actions,
                    renderers: collection.context.renderers,
                    metrics: collection.context.metrics,
                    preserve_whitespace: collection.context.preserve_whitespace,
                    cursor: collection.context.cursor,
                    line_y: collection.line_y,
                    line_height: collection.line_height,
                    height: collection.context.height,
                },
                link_hits,
                span,
                source_index,
                span_x,
                None,
            );
            span_x += self.text_span_render_width(collection.context.node, span) as isize;
        }
    }
}

fn source_span_indices(
    line: &[UiTextSpan],
    source_spans: &mut SourceSpanCursor<'_>,
) -> Vec<Option<usize>> {
    line.iter().map(|span| source_spans.consume(span)).collect()
}

fn text_line_width(context: &TextLinkLineContext<'_>, line: &[UiTextSpan]) -> usize {
    span_line_width(
        context.renderers,
        line,
        context.metrics,
        context.preserve_whitespace,
    )
}
