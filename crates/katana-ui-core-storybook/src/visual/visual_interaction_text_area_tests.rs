use super::interaction_spec::StorybookInteractionSpec;

use super::render_context::ScenarioContext;

use super::screen_state::StorybookScreenState;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::{
    StorybookVisual, inspector_rows, palette, preview_detail, storybook_ui_option_contract,
    window_interaction,
};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "text-area";

const CHAT_PRESET: usize = 0;

const NEWLINE_PRESET: usize = 1;

const WRAP_PRESET: usize = 2;

const RESIZE_PRESET: usize = 3;

const AUTO_GROW_PRESET: usize = 4;

const VERTICAL_SCROLL_PRESET: usize = 5;

const HORIZONTAL_SCROLL_PRESET: usize = 6;

const TAB_BEHAVIOR_PRESET: usize = 7;

const VERTICAL_SCROLLBAR_PRESET: usize = 8;

const HORIZONTAL_SCROLLBAR_PRESET: usize = 9;

const LEADING_SLOT_PRESET: usize = 10;

const TRAILING_BUTTONS_PRESET: usize = 11;

const CLEAR_ACTION_PRESET: usize = 12;

const REQUIRED_PRESET_COUNT: usize = 24;

const REQUIRED_OPTION_COUNT: usize = 24;

const BODY_DIFF_THRESHOLD: usize = 80;

const TEXT_AREA_X_OFFSET: usize = 18;

const TEXT_AREA_Y_OFFSET: usize = 32;

const TEXT_AREA_FILL_SAMPLE_X_OFFSET: usize = 8;

const TEXT_AREA_FILL_SAMPLE_Y_OFFSET: usize = 8;

const TEXT_AREA_RESIZE_GRIP_X_OFFSET: usize = 250;

const TEXT_AREA_RESIZE_GRIP_Y_OFFSET: usize = 110;

#[path = "visual_interaction_text_area_tests/area_text_callback.rs"]
mod area_text_callback;

#[path = "visual_interaction_text_area_tests/area_text_multiline.rs"]
mod area_text_multiline;
