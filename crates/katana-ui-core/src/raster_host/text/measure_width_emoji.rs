use super::{RichTextStyle, TextRenderer, ui_span};

impl TextRenderer {
    pub fn measure_width(&self, text: &str, size: f32) -> usize {
        self.measure_width_with_emoji(text, size, false)
    }

    pub fn measure_emoji_width(&self, text: &str, size: f32) -> usize {
        self.measure_width_with_emoji(text, size, true)
    }

    pub(crate) fn measure_width_rich(&self, text: &str, style: RichTextStyle) -> usize {
        self.measure_request(vec![ui_span(text, style)], style.size, 1.0)
    }

    pub(super) fn measure_width_with_emoji(&self, text: &str, size: f32, emoji: bool) -> usize {
        self.measure_request(
            vec![ui_span(text, RichTextStyle::new(size, 0).emoji(emoji))],
            size,
            1.0,
        )
    }
}
