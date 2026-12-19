use super::canvas::Canvas;

use super::ui_tree_canvas_types::{CanvasBlitRequest, PhysicalCanvasBlitRequest};

use katana_ui_core::text_selection::UiTextSelectionRange;

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
#[path = "ui_tree_canvas_blit/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_blit/logical_glyph_source.rs"]
mod logical_glyph_source;

#[path = "ui_tree_canvas_blit/blit_canvas_scaled.rs"]
mod blit_canvas_scaled;
