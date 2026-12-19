use super::{
    LinkHitContext, SourceSpanCursor, TextLinkLineContext, UI_LINK_OPEN_ACTION_ID,
    UiHostActionPlan, UiNode, UiTextSpan, UiTreeHitRect, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeTextMetrics, UiTreeTextWrap, is_paragraph_separator,
    node_cursor, preserves_whitespace, span_visible_part_bounds,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn push_text_link_action_hits(
        &mut self,
        node: &UiNode,
        x: usize,
        logical_y: f32,
        height: usize,
        actions: &[UiHostActionPlan],
    ) {
        if !actions
            .iter()
            .any(|action| action.action_id == UI_LINK_OPEN_ACTION_ID)
        {
            return;
        }
        let cursor = node_cursor(node);
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, self.typography);
        let renderers = self.span_text_renderers(node);
        let preserve_whitespace = preserves_whitespace(node);
        let lines = UiTreeTextWrap::span_lines(renderers, node, x, self.area, metrics);
        let source_actions = source_link_actions(node, actions);
        let mut source_spans = SourceSpanCursor::new(&node.props().text.spans, preserve_whitespace);
        let mut link_hits = Vec::new();
        self.collect_text_link_lines(
            TextLinkLineContext {
                node,
                x,
                logical_y,
                height,
                cursor,
                metrics,
                renderers,
                preserve_whitespace,
                source_actions: &source_actions,
            },
            &lines,
            &mut source_spans,
            &mut link_hits,
        );
        self.hits.extend(link_hits);
    }

    pub(super) fn collect_text_link_lines(
        &self,
        context: TextLinkLineContext<'_>,
        lines: &[Vec<UiTextSpan>],
        source_spans: &mut SourceSpanCursor<'_>,
        link_hits: &mut Vec<UiTreeHostActionHit>,
    ) {
        for (line_index, line) in lines.iter().enumerate() {
            self.collect_text_link_line(context, line_index, line, source_spans, link_hits);
        }
    }
}

pub(super) fn push_link_hit(
    context: LinkHitContext<'_>,
    link_hits: &mut Vec<UiTreeHostActionHit>,
    span: &UiTextSpan,
    source_index: Option<usize>,
    span_x: isize,
    visible_bounds: Option<(usize, usize)>,
) {
    if span.link_target.trim().is_empty() {
        return;
    }
    let Some(action) = source_index
        .and_then(|index| context.source_actions.get(index))
        .and_then(Option::as_ref)
    else {
        return;
    };
    let (visible_offset, visible_width) = visible_bounds.unwrap_or_else(|| {
        span_visible_part_bounds(
            context.renderers,
            span,
            context.metrics,
            context.preserve_whitespace,
        )
    });
    let visible_x = span_x + visible_offset as isize;
    let rect_x = visible_x.max(0) as usize;
    let hidden_width = visible_x.unsigned_abs() * usize::from(visible_x.is_negative());
    let clipped_width = visible_width.saturating_sub(hidden_width);
    if clipped_width > 0 {
        link_hits.push(UiTreeHostActionHit {
            action: action.clone(),
            rect: UiTreeHitRect {
                x: rect_x,
                y: context.line_y,
                width: clipped_width,
                height: context.line_height.min(context.height),
            },
            cursor: context.cursor,
        });
    }
}

pub(super) fn source_link_actions(
    node: &UiNode,
    actions: &[UiHostActionPlan],
) -> Vec<Option<UiHostActionPlan>> {
    node.props()
        .text
        .spans
        .iter()
        .map(|span| {
            (!span.link_target.trim().is_empty())
                .then(|| {
                    actions
                        .iter()
                        .find(|action| {
                            action.action_id == UI_LINK_OPEN_ACTION_ID
                                && action.payload == span.link_target
                                && action.label == span.text
                        })
                        .cloned()
                })
                .flatten()
        })
        .collect()
}

pub(super) fn whitespace_prefix_has_line_break(value: &str) -> bool {
    value
        .chars()
        .take_while(|character| character.is_whitespace())
        .any(is_paragraph_separator)
}
