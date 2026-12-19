use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{StorybookWindowState, TextInputKey, apply_click};

use super::{
    StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract,
    window_interaction,
};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "text-input";

const VALUE_PRESET: usize = 0;

const IME_PRESET: usize = 1;

const READONLY_PRESET: usize = 2;

const PLACEHOLDER_PRESET: usize = 3;

const RESERVED_SLOT_PRESET: usize = 4;

const LEADING_ICON_PRESET: usize = 5;

const ICON_BUTTONS_PRESET: usize = 6;

const INVALID_PRESET: usize = 7;

const THEME_PRESET: usize = 8;

const REQUIRED_PRESET_COUNT: usize = 15;

const REQUIRED_OPTION_COUNT: usize = 15;

const BODY_DIFF_THRESHOLD: usize = 80;

const FIELD_FILL_SAMPLE_X_OFFSET: usize = 8;

const FIELD_FILL_SAMPLE_Y_OFFSET: usize = 8;

#[path = "visual_interaction_text_input_tests/input_text_focus.rs"]
mod input_text_focus;

#[path = "visual_interaction_text_input_tests/input_text_state.rs"]
mod input_text_state;
use input_text_state::{render_with_state, text_input_field_rect};
