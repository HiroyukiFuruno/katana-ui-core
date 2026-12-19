use super::layout_metrics::LayoutRect;

use super::text_selection_types::SelectableTextRun;

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_selection::{UiTextGlyphBox, UiTextLineBox, UiTextSelectionModel};

use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
#[path = "text_selection_run/tests.rs"]
mod tests;

#[path = "text_selection_run/bidi_separator.rs"]
mod bidi_separator;

#[path = "text_selection_run/line_logical_glyph.rs"]
mod line_logical_glyph;
