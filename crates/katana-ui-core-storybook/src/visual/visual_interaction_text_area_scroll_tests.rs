use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::preview_detail;

use super::storybook_ui_option_contract::StorybookUiOptionContract;

use super::visual_interaction_test_support::{component_body_pixel_diff, pixel_at};

use super::window_interaction::{
    StorybookWindowState, apply_scroll_delta_at_for_test, apply_scroll_delta_x_at_for_test,
};

use super::{render, window_interaction};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

#[path = "visual_interaction_text_area_scroll_settings_tests.rs"]
mod settings_tests;

const PAGE: &str = "text-area";

const SCROLL_DELTA: f32 = 1.0;

const BODY_DIFF_THRESHOLD: usize = 80;

const VERTICAL_THUMB_X_OFFSET: usize = 5;

const VERTICAL_THUMB_Y_OFFSET: usize = 34;

const HORIZONTAL_THUMB_X_OFFSET: usize = 12;

const HORIZONTAL_THUMB_Y_OFFSET: usize = 4;

fn assert_scrollbars_hidden_without_enabled_axis(
    palette: &VisualPalette,
    default_canvas: &super::Canvas,
    vertical_canvas: &super::Canvas,
    horizontal_canvas: &super::Canvas,
    vertical_thumb: (usize, usize),
    horizontal_thumb: (usize, usize),
) {
    assert_ne!(
        Some(palette.accent),
        pixel_at(default_canvas, vertical_thumb.0, vertical_thumb.1)
    );
    assert_ne!(
        Some(palette.accent),
        pixel_at(default_canvas, horizontal_thumb.0, horizontal_thumb.1)
    );
    assert_ne!(
        Some(palette.accent),
        pixel_at(vertical_canvas, vertical_thumb.0, vertical_thumb.1)
    );
    assert_ne!(
        Some(palette.accent),
        pixel_at(horizontal_canvas, horizontal_thumb.0, horizontal_thumb.1)
    );
}

fn assert_scrollbars_render_for_enabled_axis(
    palette: &VisualPalette,
    vertical_bar_canvas: &super::Canvas,
    horizontal_bar_canvas: &super::Canvas,
    vertical_thumb: (usize, usize),
    horizontal_thumb: (usize, usize),
) {
    assert_eq!(
        Some(palette.accent),
        pixel_at(vertical_bar_canvas, vertical_thumb.0, vertical_thumb.1)
    );
    assert_eq!(
        Some(palette.accent),
        pixel_at(
            horizontal_bar_canvas,
            horizontal_thumb.0,
            horizontal_thumb.1
        )
    );
}

fn preset_index(label: &str) -> Result<usize, String> {
    StoryPresetLabels::for_page(PAGE)
        .iter()
        .position(|it| *it == label)
        .ok_or_else(|| "text-area preset".to_string())
}

fn render_with_state(state: &StorybookWindowState) -> super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

#[path = "visual_interaction_text_area_scroll_tests/area_text_enabled.rs"]
mod area_text_enabled;
