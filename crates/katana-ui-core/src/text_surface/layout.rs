use super::layout_model::{
    TextSurfaceCompositionLayout, TextSurfaceGraphemeBox, TextSurfaceLayout,
};

use crate::render_model::UiRect;

use crate::text_selection::{UiTextCaretPosition, UiTextSelectionModel, UiTextSelectionRange};

use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
mod composition_tests {
    use super::composition_layout;

    #[test]
    fn invalid_composition_inputs_fail_closed() {
        assert!(composition_layout("text", &[], 0, 0, String::new(), 0).is_none());
        assert!(composition_layout("text", &[], 0, 0, "other".to_owned(), 0).is_none());
        assert!(composition_layout("text", &[], 0, 0, "best".to_owned(), 0).is_none());
    }
}

#[path = "layout/caret_rect.rs"]
mod caret_rect;
use caret_rect::composition_layout;

#[path = "layout/grapheme_byte_composition.rs"]
mod grapheme_byte_composition;
use grapheme_byte_composition::clamp_grapheme_boundary;
