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

#[cfg(test)]
#[path = "ui_tree_canvas_text_line_width/tests.rs"]
mod tests;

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

#[path = "ui_tree_canvas_text_line_width/span_width_part.rs"]
mod span_width_part;
use span_width_part::{is_inline_whitespace, measured_text_width};
pub(in crate::raster_host) use span_width_part::{
    span_line_width, span_part_width, span_visible_part_bounds,
    span_visible_part_bounds_with_edges, whitespace_width,
};
