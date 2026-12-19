use super::{
    COLLAPSED_WHITESPACE_WIDTH_FACTOR, PRESERVED_WHITESPACE_WIDTH_FACTOR, SpanTextRenderers,
    TextRenderer, UiTextSpan, UiTreeTextMetrics, inline_whitespace_prefix_width,
    inline_whitespace_suffix_width, span_rich_text_style,
};

impl<'a> SpanTextRenderers<'a> {
    pub(in crate::raster_host) const fn new(
        text: &'a TextRenderer,
        code: &'a TextRenderer,
    ) -> Self {
        Self { text, code }
    }

    pub(in crate::raster_host) fn for_span(self, span: &UiTextSpan) -> &'a TextRenderer {
        if span.style.inline_code || span.style.monospace {
            return self.code;
        }
        self.text
    }

    pub(in crate::raster_host) fn has_independent_code_raster_config(self) -> bool {
        self.code.has_independent_raster_config()
    }
}

pub(in crate::raster_host) fn span_line_width(
    renderers: SpanTextRenderers<'_>,
    line: &[UiTextSpan],
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    line.iter()
        .map(|span| span_part_width(renderers, span, metrics, preserve_whitespace))
        .sum::<usize>()
        .max(1)
}

pub(in crate::raster_host) fn span_part_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    span_text_part_width(
        renderers,
        span,
        span.text.as_str(),
        metrics,
        preserve_whitespace,
    )
}

pub(in crate::raster_host) fn span_visible_part_bounds(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> (usize, usize) {
    span_visible_part_bounds_with_edges(renderers, span, metrics, preserve_whitespace, true, true)
}

pub(in crate::raster_host) fn span_visible_part_bounds_with_edges(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
    trim_leading: bool,
    trim_trailing: bool,
) -> (usize, usize) {
    let full_width = span_part_width(renderers, span, metrics, preserve_whitespace);
    if span.text.chars().all(is_inline_whitespace) {
        return (0, full_width);
    }

    let leading_width = if trim_leading {
        inline_whitespace_prefix_width(
            renderers,
            span,
            span.text.as_str(),
            metrics,
            preserve_whitespace,
        )
    } else {
        0
    };
    let trailing_width = if trim_trailing {
        inline_whitespace_suffix_width(
            renderers,
            span,
            span.text.as_str(),
            metrics,
            preserve_whitespace,
        )
    } else {
        0
    };
    let visible_width = full_width
        .saturating_sub(leading_width)
        .saturating_sub(trailing_width)
        .max(1);
    (leading_width, visible_width)
}

pub(super) fn span_text_part_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    text: &str,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    if span.style.inline_code || span.style.monospace {
        return measured_text_width(renderers, span, text, metrics);
    }
    let mut width = 0usize;
    let mut segment = String::new();
    for character in text.chars() {
        if character.is_whitespace() && character != '\n' {
            width = width.saturating_add(measured_text_width(renderers, span, &segment, metrics));
            segment.clear();
            width = width.saturating_add(whitespace_width(metrics, preserve_whitespace));
            continue;
        }
        segment.push(character);
    }
    width
        .saturating_add(measured_text_width(renderers, span, &segment, metrics))
        .max(1)
}

pub(super) fn measured_text_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    text: &str,
    metrics: UiTreeTextMetrics,
) -> usize {
    if text.is_empty() {
        return 0;
    }
    let renderer = renderers.for_span(span);
    renderer
        .measure_width_rich(text, span_rich_text_style(span, metrics, 0))
        .max(1)
}

pub(in crate::raster_host) fn whitespace_width(
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    let factor = if preserve_whitespace {
        PRESERVED_WHITESPACE_WIDTH_FACTOR
    } else {
        COLLAPSED_WHITESPACE_WIDTH_FACTOR
    };
    (metrics.font_size * factor).ceil() as usize
}

pub(super) fn is_inline_whitespace(character: char) -> bool {
    character.is_whitespace() && character != '\n'
}
