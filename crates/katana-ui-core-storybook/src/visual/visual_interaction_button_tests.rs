use super::button_options::{StorybookButtonOptionControl, StorybookButtonOptions, control_rect};

use super::button_options_draw;

use super::render_context::ScenarioContext;

use super::visual_interaction_test_support::{
    component_body_pixel_diff, pixel_at, rect_non_background_pixels, rect_pixel_diff,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{StorybookVisual, palette, preview, preview_detail, render};

const DARK_THEME: &str = "dark";

const BUTTON_PAGE: &str = "button";

const TEXT_BUTTON_PAGE: &str = "text-button";

const SVG_BUTTON_PAGE: &str = "svg-button";

const ICON_TEXT_BUTTON_PAGE: &str = "icon-text-button";

const DEFAULT_PRESET: usize = 0;

const INTERACTIVE_PRESET: usize = 1;

const EDGE_PRESET: usize = 2;

const COMPONENT_BODY_DIFF_THRESHOLD: usize = 80;

const MIN_BUTTON_WIDTH: usize = 96;

const MIN_BUTTON_HEIGHT: usize = 36;

const BUTTON_PRESSED_FILL: u32 = 0x557846;

const BUTTON_FILL_PROBE_OFFSET: usize = 8;

const BUTTON_HOVER_DIFF_THRESHOLD: usize = 24;

const BUTTON_MAX_CONFIGURED_RIGHT: usize = 320;

const BUTTON_STATUS_GAP: usize = 24;

const SUMMARY_SETTING_INDEX: usize = 2;

#[path = "visual_interaction_button_tests/button_distinct_presets.rs"]
mod button_distinct_presets;

#[path = "visual_interaction_button_tests/button_updates_preset.rs"]
mod button_updates_preset;
use button_updates_preset::assert_button_family_presets_render_distinct;
