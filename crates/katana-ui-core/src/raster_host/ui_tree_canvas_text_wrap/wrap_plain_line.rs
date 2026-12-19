use super::{
    COMPACT_DOCUMENT_RASTER_WRAP_SCALE, PLAIN_LINE_CACHE, PlainLineCacheKey, SpanTextRenderers,
    SpanWrapState, TextRenderer, UiNode, UiTextSpan, UiTextWrapMode, UiTreeRenderArea,
    UiTreeTextMetrics, UiTreeTextWrap, WrappedTextLine, alert_plain_lines_with_metadata,
    available_width, is_compact_document_text, is_paragraph_separator, paragraph_lines,
    plain_lines_with_separator_metadata, preserves_whitespace, remember_plain_lines,
    span_no_wrap_lines_with_metadata,
};

impl UiTreeTextWrap {
    #[cfg(test)]
    pub(in crate::raster_host) fn cached_plain_line_count_for_test() -> usize {
        PLAIN_LINE_CACHE.with(|cache| cache.borrow().len())
    }

    pub(in super::super) fn plain_lines(
        renderer: &TextRenderer,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<String> {
        Self::plain_lines_with_metadata(renderer, node, x, area, metrics)
            .into_iter()
            .map(|line| line.content)
            .collect()
    }

    pub(in super::super) fn plain_lines_with_metadata(
        renderer: &TextRenderer,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<WrappedTextLine<String>> {
        let max_width = available_width(node, x, area);
        let wrap_metrics = wrap_metrics_for_node(node, metrics);
        let cache_key = PlainLineCacheKey::from_node(renderer, node, max_width, wrap_metrics);
        let contains_separator = node.props().label.chars().any(is_paragraph_separator);
        if !contains_separator && let Some(lines) = cached_plain_lines(&cache_key) {
            return lines;
        }
        if !should_wrap(node) {
            let lines = paragraph_lines(&node.props().label);
            if !contains_separator {
                remember_plain_lines(cache_key, &lines);
            }
            return lines;
        }
        let lines = if node.props().text.role == "alert" {
            alert_plain_lines_with_metadata(&node.props().label)
        } else {
            plain_lines_with_separator_metadata(&node.props().label, |line| {
                wrap_plain_line(renderer, line, max_width, wrap_metrics)
            })
        };
        if !contains_separator {
            remember_plain_lines(cache_key, &lines);
        }
        lines
    }

    pub(in crate::raster_host) fn span_lines(
        renderers: SpanTextRenderers<'_>,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<Vec<UiTextSpan>> {
        Self::span_lines_with_metadata(renderers, node, x, area, metrics)
            .into_iter()
            .map(|line| line.content)
            .collect()
    }

    pub(in super::super) fn span_lines_with_metadata(
        renderers: SpanTextRenderers<'_>,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<WrappedTextLine<Vec<UiTextSpan>>> {
        if !should_wrap(node) {
            return span_no_wrap_lines_with_metadata(&node.props().text.spans);
        }
        let mut state =
            SpanWrapState::new(available_width(node, x, area), preserves_whitespace(node));
        let wrap_metrics = wrap_metrics_for_node(node, metrics);
        state.push_spans(renderers, &node.props().text.spans, wrap_metrics);
        state.finish_with_metadata()
    }
}

impl PlainLineCacheKey {
    pub(super) fn from_node(
        renderer: &TextRenderer,
        node: &UiNode,
        width: usize,
        metrics: UiTreeTextMetrics,
    ) -> Self {
        Self {
            node_id: node.id().as_str().to_string(),
            label: node.props().label.clone(),
            role: node.props().text.role.clone(),
            font_role: node.props().font_role.clone(),
            wrap: should_wrap(node),
            width,
            font_size_bits: metrics.font_size.to_bits(),
            line_height: metrics.line_height,
            renderer_identity: renderer.layout_identity(),
        }
    }
}

pub(super) fn cached_plain_lines(key: &PlainLineCacheKey) -> Option<Vec<WrappedTextLine<String>>> {
    PLAIN_LINE_CACHE.with(|cache| cache.borrow().get(key).cloned())
}

pub(super) fn should_wrap(node: &UiNode) -> bool {
    matches!(node.props().text.wrap, UiTextWrapMode::Wrap)
}

pub(super) fn wrap_plain_line(
    renderer: &TextRenderer,
    line: &str,
    max_width: usize,
    metrics: UiTreeTextMetrics,
) -> Vec<WrappedTextLine<String>> {
    let spans = vec![UiTextSpan {
        text: line.to_string(),
        style: Default::default(),
        link_target: String::new(),
    }];
    let mut state = SpanWrapState::new(max_width, false);
    state.push_spans(SpanTextRenderers::new(renderer, renderer), &spans, metrics);
    state
        .finish_with_metadata()
        .into_iter()
        .map(|line| WrappedTextLine {
            content: line
                .content
                .into_iter()
                .map(|segment| segment.text)
                .collect(),
            separator_before: line.separator_before,
            separator_is_explicit: line.separator_is_explicit,
        })
        .collect()
}

pub(super) fn wrap_metrics_for_node(
    node: &UiNode,
    mut metrics: UiTreeTextMetrics,
) -> UiTreeTextMetrics {
    if is_compact_document_text(node, metrics) {
        metrics.font_size *= COMPACT_DOCUMENT_RASTER_WRAP_SCALE;
    }
    metrics
}
