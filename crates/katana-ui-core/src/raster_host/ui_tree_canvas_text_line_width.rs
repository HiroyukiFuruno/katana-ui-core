use crate::raster_host::text::{RichTextStyle, TextRenderer};
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use katana_ui_core::render_model::{UiNode, UiTextSpan};

const PRESERVED_WHITESPACE_WIDTH_FACTOR: f32 = 0.58;
const COLLAPSED_WHITESPACE_WIDTH_FACTOR: f32 = 0.30;

#[derive(Clone, Copy)]
pub(in crate::raster_host) struct SpanTextRenderers<'a> {
    text: &'a TextRenderer,
    code: &'a TextRenderer,
}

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

fn span_text_part_width(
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

fn measured_text_width(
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

pub(in crate::raster_host) fn span_rich_text_style(
    span: &UiTextSpan,
    metrics: UiTreeTextMetrics,
    color: u32,
) -> RichTextStyle {
    RichTextStyle::new(metrics.font_size, color)
        .bold(span.style.bold)
        .italic(span.style.italic)
        .monospace(span.style.inline_code || span.style.monospace)
        .emoji(span.style.emoji)
        .raster_vertical_scale(metrics.raster_vertical_scale)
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

pub(in crate::raster_host) fn preserves_whitespace(node: &UiNode) -> bool {
    node.props().text.role == "code"
}

fn inline_whitespace_prefix_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    text: &str,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    let whitespace = text
        .chars()
        .take_while(|character| is_inline_whitespace(*character))
        .collect::<String>();
    if span.style.inline_code || span.style.monospace {
        return measured_text_width(renderers, span, text, metrics).saturating_sub(
            measured_text_width(renderers, span, &text[whitespace.len()..], metrics),
        );
    }
    inline_whitespace_width(&whitespace, metrics, preserve_whitespace)
}

fn inline_whitespace_suffix_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    text: &str,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    let whitespace = text
        .chars()
        .rev()
        .take_while(|character| is_inline_whitespace(*character))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    if span.style.inline_code || span.style.monospace {
        return measured_text_width(renderers, span, text, metrics).saturating_sub(
            measured_text_width(
                renderers,
                span,
                &text[..text.len().saturating_sub(whitespace.len())],
                metrics,
            ),
        );
    }
    inline_whitespace_width(&whitespace, metrics, preserve_whitespace)
}

fn inline_whitespace_width(
    text: &str,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    text.chars()
        .map(|_| whitespace_width(metrics, preserve_whitespace))
        .sum()
}

fn is_inline_whitespace(character: char) -> bool {
    character.is_whitespace() && character != '\n'
}

#[cfg(test)]
mod tests {
    use super::{SpanTextRenderers, span_rich_text_style, span_visible_part_bounds_with_edges};
    use crate::raster_host::text::TextRenderer;
    use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
    use katana_ui_core::facade::UiCoreFacade;
    use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTextSpan, UiTextSpanStyle};
    use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};

    #[test]
    fn inline_code_and_monospace_spans_retain_their_raster_face_request() {
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "span"));
        let inline_code = UiTextSpan {
            text: "code".to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        };
        let monospace = UiTextSpan {
            text: "mono".to_owned(),
            style: UiTextSpanStyle {
                monospace: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        };

        assert!(span_rich_text_style(&inline_code, metrics, 0).uses_monospace());
        assert!(span_rich_text_style(&monospace, metrics, 0).uses_monospace());
        assert!(!span_rich_text_style(&UiTextSpan::plain("plain"), metrics, 0).uses_monospace());
    }

    #[test]
    fn span_renderers_report_an_independent_code_raster_config() {
        let facade = UiCoreFacade::default();
        let text = TextRenderer::load(&facade, "body");
        let code = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::System,
        );
        assert!(SpanTextRenderers::new(&text, &code).has_independent_code_raster_config());
        assert!(!SpanTextRenderers::new(&text, &text).has_independent_code_raster_config());
    }

    #[test]
    fn visible_span_bounds_cover_whitespace_and_untrimmed_edges() {
        let facade = UiCoreFacade::default();
        let text = TextRenderer::load(&facade, "body");
        let code = TextRenderer::load(&facade, "code");
        let renderers = SpanTextRenderers::new(&text, &code);
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "span"));

        let whitespace = UiTextSpan::plain(" ");
        let (_, whitespace_width) =
            span_visible_part_bounds_with_edges(renderers, &whitespace, metrics, false, true, true);
        assert!(whitespace_width > 0);

        let word = UiTextSpan::plain("word");
        assert_eq!(
            span_visible_part_bounds_with_edges(renderers, &word, metrics, false, false, false).0,
            0
        );
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas_bidi_highlight_contract_tests.rs"]
mod bidi_highlight_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_bidi_selection_contract_tests.rs"]
mod bidi_selection_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_inline_code_contract_tests.rs"]
mod inline_code_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_inline_code_whitespace_contract_tests.rs"]
mod inline_code_whitespace_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_preserved_whitespace_copy_contract_tests.rs"]
mod preserved_whitespace_copy_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_prose_soft_wrap_copy_contract_tests.rs"]
mod prose_soft_wrap_copy_contract_tests;
#[cfg(test)]
#[path = "ui_tree_canvas_soft_wrap_copy_contract_tests.rs"]
mod soft_wrap_copy_contract_tests;
