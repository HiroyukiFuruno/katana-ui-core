use super::super::dedicated_dod_form_input_live_layout::{
    FIELD_HEIGHT, FIELD_TRAILING_BUTTON_COUNT, FIELD_X, FIELD_Y,
    text_input_trailing_icon_button_rects,
};

use super::{
    Canvas, INPUT_ICON_BUTTONS_PRESET_INDEX, INPUT_LEADING_ICON_PRESET_INDEX,
    INPUT_PLACEHOLDER_PRESET_INDEX, INPUT_READONLY_PRESET_INDEX, INPUT_RESERVED_SLOT_PRESET_INDEX,
    TextRenderer, VisualPalette, m,
};

use crate::visual::layout_metrics::LayoutRect;

use crate::visual::text::TextBox;

const PLACEHOLDER_TEXT: &str = "ファイル名で検索...";

const TRAILING_BUTTON_LABELS: [&str; FIELD_TRAILING_BUTTON_COUNT] = [".*", "ab", "Aa"];

const SEARCH_ICON_LEFT_IN_FIELD: usize = 8;

const SEARCH_ICON_VIEWBOX_SIZE: usize = 16;

const SEARCH_ICON_SOURCE_VIEWBOX_SIZE: f32 = 24.0;

const SEARCH_ICON_CIRCLE_CENTER: f32 = 11.0;

const SEARCH_ICON_CIRCLE_RADIUS: f32 = 8.0;

const SEARCH_ICON_LINE_START: f32 = 16.65;

const SEARCH_ICON_LINE_END: f32 = 21.0;

const SEARCH_ICON_STROKE_WIDTH: f32 = 2.0;

const SOURCE_PIXEL_CENTER_OFFSET: f32 = 0.5;

const HOVER_INNER_BORDER_INSET: usize = 1;

const HOVER_INNER_BORDER_SHRINK: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LeadingSlotMode {
    None,
    Reserved,
    SearchIcon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TextInputChrome {
    pub(super) leading_slot: LeadingSlotMode,
    pub(super) trailing_icon_buttons: bool,
    pub(super) readonly: bool,
    pub(super) placeholder: Option<&'static str>,
}

pub(super) fn draw_trailing_icon_buttons(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    x: usize,
    y: usize,
    visible: bool,
    hovered_index: Option<usize>,
) {
    if !visible {
        return;
    }
    for (index, (rect, label)) in text_input_trailing_icon_button_rects(x, y)
        .into_iter()
        .zip(TRAILING_BUTTON_LABELS)
        .enumerate()
    {
        let hovered = hovered_index == Some(index);
        let border = if hovered {
            palette.hover_border
        } else {
            palette.border
        };
        canvas.fill_rect(rect.x, rect.y, rect.width, rect.height, palette.panel);
        canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, border);
        if hovered {
            canvas.stroke_rect(
                rect.x + HOVER_INNER_BORDER_INSET,
                rect.y + HOVER_INNER_BORDER_INSET,
                rect.width - HOVER_INNER_BORDER_SHRINK,
                rect.height - HOVER_INNER_BORDER_SHRINK,
                border,
            );
        }
        text.draw_in_box(
            canvas,
            label,
            TextBox::centered(rect.x, rect.y, rect.width, rect.height),
            m::FONT_8,
            palette.text,
        );
    }
}

#[path = "dedicated_dod_form_input_live_text_input_chrome/draw_search_icon.rs"]
mod draw_search_icon;
pub(super) use draw_search_icon::{chrome_for_preset, draw_leading_slot};
#[cfg(test)]
pub(in crate::visual) use draw_search_icon::{
    search_icon_visual_rect_for_test, search_svg_fixture_for_test,
};
