use super::{
    Canvas, layout_metrics, palette, panel_scroll_state, panel_scrollbars, preview_detail, render,
    screen_state, storybook_ui_option_contract,
};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const PANEL_PAGE: &str = "panel";

const DEFAULT_PRESET: usize = 0;

const PANEL_DIFF_THRESHOLD: usize = 180;

const PREVIEW_SLOT_X: usize = 174;

const PREVIEW_SLOT_Y: usize = 64;

const PREVIEW_SLOT_WIDTH: usize = 296;

const PREVIEW_SLOT_HEIGHT: usize = 192;

const CHILD_SCROLLBAR_RIGHT_INSET: usize = 12;

const CHILD_SCROLLBAR_TOP_INSET: usize = 8;

const CHILD_SCROLLBAR_TRACK_WIDTH: usize = 5;

const CHILD_SCROLLBAR_VERTICAL_INSET: usize = 16;

fn region_pixel_diff(
    before: &Canvas,
    after: &Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> usize {
    let mut diff = 0;
    for current_y in y..y + height {
        for current_x in x..x + width {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}

fn color_count(canvas: &Canvas, rect: layout_metrics::LayoutRect, color: u32) -> usize {
    let mut count = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            if pixel_at(canvas, current_x, current_y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}

#[path = "panel_scroll_panel_contract_tests/panel_preview_story.rs"]
mod panel_preview_story;
use panel_preview_story::pixel_at;
