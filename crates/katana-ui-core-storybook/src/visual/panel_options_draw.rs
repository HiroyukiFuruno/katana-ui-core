use crate::visual::canvas::Canvas;

use crate::visual::layout_metrics::{
    LayoutRect, button_setting_hit_rect, panel_active_details_rect, panel_active_nav_rect,
    panel_active_preview_rect, panel_scrollbar_off_rect, panel_scrollbar_on_rect,
};

use crate::visual::palette::VisualPalette;

use crate::visual::panel_screen_state::PanelChildKey;

use crate::visual::render_context::ScenarioContext;

use crate::visual::text::{TextRenderer, TextVerticalBox};

const SECTION_HEIGHT: usize = 158;

const ROW_HEIGHT: usize = 24;

const ROW_GAP: usize = 6;

const TITLE_OFFSET_Y: usize = 12;

const SECTION_X_OFFSET: usize = 10;

const SECTION_WIDTH_INSET: usize = 36;

const SECTION_ACCENT_WIDTH: usize = 4;

const CONTROL_VALUE_X: usize = 94;

const SCROLL_VALUE_WIDTH: usize = 168;

const LABEL_ROW_WIDTH: usize = 274;

const TEXT_PADDING_X: usize = 8;

const SEGMENT_TEXT_OFFSET_X: usize = 6;

const LABEL_SIZE: f32 = 10.5;

const VALUE_SIZE: f32 = 10.0;

fn draw_segment(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    rect: LayoutRect,
    label: &str,
    active: bool,
) {
    canvas.fill_rect(
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        if active {
            palette.accent
        } else {
            palette.surface
        },
    );
    canvas.stroke_rect(rect.x, rect.y, rect.width, rect.height, palette.border);
    text.draw_centered(
        canvas,
        label,
        rect.x + SEGMENT_TEXT_OFFSET_X,
        TextVerticalBox::new(rect.y, rect.height as f32),
        VALUE_SIZE,
        if active {
            palette.background
        } else {
            palette.text
        },
    );
}

#[path = "panel_options_draw/draw_row.rs"]
mod draw_row;
pub(in crate::visual) use draw_row::draw_controls;
