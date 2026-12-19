use super::{UiTextGlyphBox, UiTextLineBox, UiTextPasteResult, UiTextSelectionRange};

use crate::render_model::UiRect;

use serde::{Deserialize, Serialize};

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiTextSelectionModel {
    text: String,
    lines: Vec<UiTextLineBox>,
    #[serde(skip)]
    resolved_bidi_rtl: Option<bool>,
}

#[path = "model_caret.rs"]
mod model_caret;

#[cfg(test)]
#[path = "model/tests.rs"]
mod tests;

#[path = "model/line_for_y.rs"]
mod line_for_y;

#[path = "model/text_selection_range.rs"]
mod text_selection_range;
