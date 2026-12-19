use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::{StorybookVisual, palette, preview_detail, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use crate::test_assert::KucTestExpect;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "checkbox";

const UNCHECKED_PRESET: usize = 0;

const CHECKED_PRESET: usize = 1;

const DISABLED_PRESET: usize = 2;

const FOCUS_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const ROW_FILL_SAMPLE_X_OFFSET: usize = 4;

const ROW_FILL_SAMPLE_Y_OFFSET: usize = 2;

const ROW_BORDER_SAMPLE_X_OFFSET: usize = 8;

const MARK_FILL_SAMPLE_X_OFFSET: usize = 2;

const MARK_FILL_SAMPLE_Y_OFFSET: usize = 2;

const CHECK_GLYPH_SAMPLE_X_OFFSET: usize = 10;

const CHECK_GLYPH_SAMPLE_Y_OFFSET: usize = 7;

const CHECK_GLYPH_COLOR: u32 = 0xf8fafc;

const MIN_CHECKBOX_MARK_SIZE: usize = 20;

const MIN_CHECKBOX_ROW_HEIGHT: usize = 36;

const MIN_CHECKBOX_ROW_WIDTH: usize = 240;

const MIN_CHECKBOX_LABEL_GAP_AFTER_MARK: usize = 12;

const MIN_CHECKBOX_ROW_STATUS_GAP: usize = 16;

const MIN_CHECKBOX_CONTROL_HEIGHT: usize = 24;

const MIN_CHECKBOX_STATUS_WIDTH: usize = 150;

const MODERN_CHROME_CORNER_INSET: usize = 6;

const MIN_ROUNDED_CHROME_COLOR_COUNT: usize = 3;

#[path = "visual_interaction_checkbox_tests/checkbox_row_rows.rs"]
mod checkbox_row_rows;

#[path = "visual_interaction_checkbox_tests/checkbox_color_selection.rs"]
mod checkbox_color_selection;
