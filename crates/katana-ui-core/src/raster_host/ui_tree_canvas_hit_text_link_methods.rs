use super::{
    UI_LINK_OPEN_ACTION_ID, UiHostActionPlan, UiNode, UiTextSpan, UiTreeHitRect,
    UiTreeHostActionHit, UiTreeHostActionHitCollector, UiTreeTextMetrics, UiTreeTextRoleRenderer,
    node_cursor,
};
use crate::raster_host::ui_tree_canvas_text::is_paragraph_separator;
use crate::raster_host::ui_tree_canvas_text::text_lines::text_wrap::UiTreeTextWrap;
use crate::raster_host::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_visible_part_bounds,
};

#[path = "ui_tree_canvas_hit_text_link_line.rs"]
mod line;
use line::TextLinkLineContext;

#[derive(Clone, Copy)]
pub(super) struct LinkHitContext<'a> {
    pub(super) source_actions: &'a [Option<UiHostActionPlan>],
    pub(super) renderers: SpanTextRenderers<'a>,
    pub(super) metrics: UiTreeTextMetrics,
    pub(super) preserve_whitespace: bool,
    pub(super) cursor: crate::render_model::UiCursor,
    pub(super) line_y: usize,
    pub(super) line_height: usize,
    pub(super) height: usize,
}

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn push_text_link_action_hits(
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

    fn collect_text_link_lines(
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

fn push_link_hit(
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

fn source_link_actions(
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

struct SourceSpanCursor<'a> {
    spans: &'a [UiTextSpan],
    index: usize,
    offset: usize,
    preserve_whitespace: bool,
}

impl<'a> SourceSpanCursor<'a> {
    fn new(spans: &'a [UiTextSpan], preserve_whitespace: bool) -> Self {
        Self {
            spans,
            index: 0,
            offset: 0,
            preserve_whitespace,
        }
    }

    fn consume(&mut self, rendered: &UiTextSpan) -> Option<usize> {
        self.skip_normalized_whitespace(rendered.text.as_str());
        let source = self.spans.get(self.index)?;
        let source_index = self.index;
        self.offset = self.offset.saturating_add(rendered.text.len());
        if self.offset >= source.text.len() {
            self.index += 1;
            self.offset = 0;
        }
        Some(source_index)
    }

    fn skip_normalized_whitespace(&mut self, rendered: &str) {
        while let Some(source) = self.spans.get(self.index) {
            let remaining = &source.text[self.offset..];
            if remaining.is_empty() {
                self.index += 1;
                self.offset = 0;
                continue;
            }
            if remaining.starts_with(rendered) {
                return;
            }
            let Some(whitespace) = remaining
                .chars()
                .next()
                .filter(|character| character.is_whitespace())
            else {
                return;
            };
            if self.preserve_whitespace && !whitespace_prefix_has_line_break(remaining) {
                return;
            }
            self.offset += whitespace.len_utf8();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster_host::TextRenderer;
    use katana_ui_core::facade::UiCoreFacade;
    use katana_ui_core::render_model::{UiCursor, UiNodeKind};
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn link_span_without_a_matching_host_action_does_not_create_a_hit() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let node = UiNode::new(UiNodeKind::Text, "link");
        let metrics = UiTreeTextMetrics::for_node(&node);
        let span = UiTextSpan {
            text: "link".to_owned(),
            style: Default::default(),
            link_target: "https://example.test/unplanned".to_owned(),
        };
        let context = LinkHitContext {
            source_actions: &[],
            renderers: SpanTextRenderers::new(&renderer, &renderer),
            metrics,
            preserve_whitespace: false,
            cursor: UiCursor::Pointer,
            line_y: 0,
            line_height: 20,
            height: 20,
        };
        let mut hits = Vec::new();

        push_link_hit(context, &mut hits, &span, None, 0, None);

        assert!(
            hits.is_empty(),
            "an unplanned link must not be externally actionable"
        );
    }
}

fn whitespace_prefix_has_line_break(value: &str) -> bool {
    value
        .chars()
        .take_while(|character| character.is_whitespace())
        .any(is_paragraph_separator)
}

#[cfg(test)]
mod source_cursor_tests {
    use super::{SourceSpanCursor, UiTextSpan};

    #[test]
    fn normalization_never_discards_source_text_or_preserved_indentation() {
        for (source, preserve_whitespace, expected_offset) in [
            ("prefix suffix", false, 0),
            (" suffix", true, 0),
            (" \n suffix", true, 2),
            (" \r suffix", true, 2),
            (" \u{2029} suffix", true, 4),
        ] {
            let spans = [UiTextSpan::plain(source)];
            let mut cursor = SourceSpanCursor::new(&spans, preserve_whitespace);
            cursor.skip_normalized_whitespace("suffix");

            assert_eq!(0, cursor.index);
            assert_eq!(expected_offset, cursor.offset);
        }
    }
}
