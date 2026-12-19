use super::super::super::text::TextRenderer;

use super::super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::super::super::ui_tree_canvas_types::UiTreeRenderArea;

use super::wrap_state::SpanWrapState;

pub(super) use super::wrap_state::span_segments;

use crate::visual::ui_tree_canvas_text_line_width::SpanTextRenderers;

#[cfg(test)]
use crate::visual::ui_tree_canvas_text_line_width::span_part_width;

use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextWrapMode};

use std::cell::RefCell;

use std::collections::HashMap;

const MIN_TEXT_WIDTH: usize = 120;

const COMPACT_DOCUMENT_FONT_SIZE: f32 = 14.0;

const COMPACT_DOCUMENT_RASTER_WRAP_SCALE: f32 = 1.10;

const ALERT_TITLE_MAX_CHARS: usize = 12;

const ALERT_BODY_MAX_CHARS: usize = 58;

const MAX_PLAIN_LINE_CACHE_ENTRIES: usize = 4_096;

thread_local! {
    static PLAIN_LINE_CACHE: RefCell<HashMap<PlainLineCacheKey, Vec<String>>> =
        RefCell::new(HashMap::new());
}

pub(super) struct UiTreeTextWrap;

#[derive(Clone, PartialEq, Eq, Hash)]
struct PlainLineCacheKey {
    node_id: String,
    label: String,
    role: String,
    font_role: String,
    wrap: bool,
    width: usize,
    font_size_bits: u32,
    line_height: usize,
}

fn alert_plain_lines(label: &str) -> Vec<String> {
    let mut lines = label.split('\n');
    let title = lines.next().unwrap_or_default();
    let body_lines = lines.collect::<Vec<_>>();
    let title_max_chars = if body_lines.is_empty() {
        ALERT_TITLE_MAX_CHARS
    } else {
        ALERT_BODY_MAX_CHARS
    };
    let mut wrapped = fixed_char_chunks(title, title_max_chars);
    for body in body_lines {
        wrapped.extend(fixed_char_chunks(body, ALERT_BODY_MAX_CHARS));
    }
    wrapped
}

fn fixed_char_chunks(text: &str, max_chars: usize) -> Vec<String> {
    let characters = text.chars().collect::<Vec<_>>();
    let mut chunks = Vec::new();
    for chunk in characters.chunks(max_chars) {
        chunks.push(chunk.iter().collect());
    }
    if chunks.is_empty() {
        chunks.push(String::new());
    }
    chunks
}

trait SpanWrapStateExt {
    fn tap_segments(
        self,
        renderers: SpanTextRenderers<'_>,
        spans: Vec<UiTextSpan>,
        metrics: UiTreeTextMetrics,
    ) -> Vec<Vec<UiTextSpan>>;
}

#[cfg(test)]
fn span_width(
    renderers: SpanTextRenderers<'_>,
    span: &UiTextSpan,
    metrics: UiTreeTextMetrics,
    preserve_whitespace: bool,
) -> usize {
    span_part_width(renderers, span, metrics, preserve_whitespace)
}

fn available_width(node: &UiNode, x: usize, area: UiTreeRenderArea) -> usize {
    let explicit_width = dimension_px(&node.props().common.width);
    if explicit_width > 0 {
        return explicit_width
            .saturating_sub(dimension_px(&node.props().common.margin.left))
            .saturating_sub(dimension_px(&node.props().common.margin.right))
            .saturating_sub(dimension_px(&node.props().common.padding.right))
            .max(MIN_TEXT_WIDTH);
    }
    area.width
        .saturating_sub(x.saturating_sub(area.x))
        .saturating_sub(dimension_px(&node.props().common.padding.right))
        .max(MIN_TEXT_WIDTH)
}

fn dimension_px(value: &katana_ui_core::render_model::UiDimension) -> usize {
    match value {
        katana_ui_core::render_model::UiDimension::Px(value) => usize::from(*value),
        _ => 0,
    }
}

fn is_compact_document_text(node: &UiNode, metrics: UiTreeTextMetrics) -> bool {
    metrics.font_size <= COMPACT_DOCUMENT_FONT_SIZE
        && matches!(
            node.props().text.role.as_str(),
            "body"
                | "document-export-body"
                | "html-centered"
                | "html-right"
                | "html-left"
                | "html-block"
                | "html-accordion"
                | "html-accordion-body"
                | "html-centered-preview"
                | "html-right-preview"
                | "html-left-preview"
                | "html-block-preview"
                | "html-accordion-preview"
                | "html-accordion-body-preview"
                | "list"
                | "list-item"
                | "blockquote"
                | "footnote"
        )
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_wrap/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text_wrap/wrap_plain_lines.rs"]
mod wrap_plain_lines;

#[cfg(test)]
use wrap_plain_lines::{remember_plain_lines, span_no_wrap_lines};
