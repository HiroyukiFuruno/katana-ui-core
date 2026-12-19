use super::{
    COMPACT_DOCUMENT_RASTER_WRAP_SCALE, MAX_PLAIN_LINE_CACHE_ENTRIES, PLAIN_LINE_CACHE,
    PlainLineCacheKey, SpanTextRenderers, SpanWrapState, SpanWrapStateExt, TextRenderer, UiNode,
    UiTextSpan, UiTextWrapMode, UiTreeRenderArea, UiTreeTextMetrics, UiTreeTextWrap,
    alert_plain_lines, available_width, is_compact_document_text, span_segments,
};

impl UiTreeTextWrap {
    pub(in super::super) fn plain_lines(
        renderer: &TextRenderer,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<String> {
        let max_width = available_width(node, x, area);
        let wrap_metrics = wrap_metrics_for_node(node, metrics);
        let cache_key = PlainLineCacheKey::from_node(node, max_width, wrap_metrics);
        if let Some(lines) = cached_plain_lines(&cache_key) {
            return lines;
        }
        if !should_wrap(node) {
            let lines: Vec<String> = node.props().label.split('\n').map(str::to_string).collect();
            remember_plain_lines(cache_key, &lines);
            return lines;
        }
        let lines = if node.props().text.role == "alert" {
            alert_plain_lines(&node.props().label)
        } else {
            node.props()
                .label
                .split('\n')
                .flat_map(|line| wrap_plain_line(renderer, line, max_width, wrap_metrics))
                .collect()
        };
        remember_plain_lines(cache_key, &lines);
        lines
    }

    pub(in super::super) fn span_lines(
        renderers: SpanTextRenderers<'_>,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        metrics: UiTreeTextMetrics,
    ) -> Vec<Vec<UiTextSpan>> {
        if !should_wrap(node) {
            return span_no_wrap_lines(&node.props().text.spans);
        }
        let mut state =
            SpanWrapState::new(available_width(node, x, area), preserves_whitespace(node));
        let wrap_metrics = wrap_metrics_for_node(node, metrics);
        for span in &node.props().text.spans {
            for segment in span_segments(span) {
                state.push(renderers, segment, wrap_metrics);
            }
        }
        state.finish()
    }
}

impl PlainLineCacheKey {
    pub(super) fn from_node(node: &UiNode, width: usize, metrics: UiTreeTextMetrics) -> Self {
        Self {
            node_id: node.id().as_str().to_string(),
            label: node.props().label.clone(),
            role: node.props().text.role.clone(),
            font_role: node.props().font_role.clone(),
            wrap: should_wrap(node),
            width,
            font_size_bits: metrics.font_size.to_bits(),
            line_height: metrics.line_height,
        }
    }
}

pub(super) fn cached_plain_lines(key: &PlainLineCacheKey) -> Option<Vec<String>> {
    PLAIN_LINE_CACHE.with(|cache| cache.borrow().get(key).cloned())
}

pub(super) fn remember_plain_lines(key: PlainLineCacheKey, lines: &[String]) {
    PLAIN_LINE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= MAX_PLAIN_LINE_CACHE_ENTRIES {
            cache.clear();
        }
        cache.insert(key, lines.to_vec());
    });
}

pub(super) fn should_wrap(node: &UiNode) -> bool {
    matches!(node.props().text.wrap, UiTextWrapMode::Wrap)
}

pub(super) fn span_no_wrap_lines(spans: &[UiTextSpan]) -> Vec<Vec<UiTextSpan>> {
    let mut lines = vec![Vec::new()];
    for span in spans {
        push_no_wrap_span(&mut lines, span);
    }
    lines
}

pub(super) fn push_no_wrap_span(lines: &mut Vec<Vec<UiTextSpan>>, span: &UiTextSpan) {
    for (index, part) in span.text.split('\n').enumerate() {
        if index > 0 {
            lines.push(Vec::new());
        }
        if part.is_empty() {
            continue;
        }
        let mut segment = span.clone();
        segment.text = part.to_string();
        let line_index = lines.len() - 1;
        lines[line_index].push(segment);
    }
}

pub(super) fn wrap_plain_line(
    renderer: &TextRenderer,
    line: &str,
    max_width: usize,
    metrics: UiTreeTextMetrics,
) -> Vec<String> {
    let spans = vec![UiTextSpan {
        text: line.to_string(),
        style: Default::default(),
        link_target: String::new(),
    }];
    SpanWrapState::new(max_width, false)
        .tap_segments(SpanTextRenderers::new(renderer, renderer), spans, metrics)
        .into_iter()
        .map(|segments| segments.into_iter().map(|segment| segment.text).collect())
        .collect()
}

impl SpanWrapStateExt for SpanWrapState {
    fn tap_segments(
        mut self,
        renderers: SpanTextRenderers<'_>,
        spans: Vec<UiTextSpan>,
        metrics: UiTreeTextMetrics,
    ) -> Vec<Vec<UiTextSpan>> {
        for span in &spans {
            for segment in span_segments(span) {
                self.push(renderers, segment, metrics);
            }
        }
        self.finish()
    }
}

pub(super) fn preserves_whitespace(node: &UiNode) -> bool {
    node.props().text.role == "code" || node.props().font_role == "code"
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
