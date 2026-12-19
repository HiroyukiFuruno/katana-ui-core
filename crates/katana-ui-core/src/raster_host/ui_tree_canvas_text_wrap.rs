use super::super::super::text::TextRenderer;

use super::super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::super::super::ui_tree_canvas_types::UiTreeRenderArea;

use super::super::is_paragraph_separator;

#[cfg(test)]
pub(super) use super::wrap_state::span_segments;

use super::wrap_state::{SpanWrapState, WrappedTextLine};

#[cfg(test)]
use crate::raster_host::ui_tree_canvas_text_line_width::span_part_width;

use crate::raster_host::ui_tree_canvas_text_line_width::{SpanTextRenderers, preserves_whitespace};

use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextWrapMode};

use katana_ui_core::text_raster::{PlatformFontCatalogFingerprint, PlatformTextFaceSelection};

use std::cell::RefCell;

use std::collections::HashMap;

#[path = "ui_tree_canvas_text_wrap_paragraphs.rs"]
mod paragraphs;

#[cfg(test)]
use paragraphs::{alert_plain_lines, fixed_char_chunks, span_no_wrap_lines};

use paragraphs::{
    alert_plain_lines_with_metadata, paragraph_lines, plain_lines_with_separator_metadata,
    span_no_wrap_lines_with_metadata,
};

const MIN_TEXT_WIDTH: usize = 120;

const COMPACT_DOCUMENT_FONT_SIZE: f32 = 14.0;

const COMPACT_DOCUMENT_RASTER_WRAP_SCALE: f32 = 1.10;

const ALERT_TITLE_MAX_CHARS: usize = 12;

const ALERT_BODY_MAX_CHARS: usize = 58;

const MAX_PLAIN_LINE_CACHE_ENTRIES: usize = 4_096;

thread_local! {
    static PLAIN_LINE_CACHE: RefCell<HashMap<PlainLineCacheKey, Vec<WrappedTextLine<String>>>> =
        RefCell::new(HashMap::new());
}

pub(in crate::raster_host) struct UiTreeTextWrap;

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
    renderer_identity: (PlatformFontCatalogFingerprint, PlatformTextFaceSelection),
}

fn remember_plain_lines(key: PlainLineCacheKey, lines: &[WrappedTextLine<String>]) {
    PLAIN_LINE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= MAX_PLAIN_LINE_CACHE_ENTRIES {
            cache.clear();
        }
        cache.insert(key, lines.to_vec());
    });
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

#[path = "ui_tree_canvas_text_wrap/wrap_plain_line.rs"]
mod wrap_plain_line;
