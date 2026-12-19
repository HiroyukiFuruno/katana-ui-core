use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::catalog::{StoryCatalog, StoryPresetLabels};

use crate::visual::dedicated_breadcrumb;

use crate::visual::window_interaction::{
    StorybookWindowState, apply_click, apply_clickable_keyboard_activation_for_audit,
    apply_hover_at, focus_clickable_at_for_audit,
};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "breadcrumb";

const TRAIL_PRESET: usize = 0;

const CLICK_PRESET: usize = 1;

const OVERFLOW_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const BAR_X: usize = 38;

const BAR_Y: usize = 46;

const BAR_SAMPLE_X_OFFSET: usize = 350;

const BAR_SAMPLE_Y_OFFSET: usize = 12;

const ROOT_INDEX: usize = 0;

const SRC_INDEX: usize = 1;

const FILE_INDEX: usize = 2;

#[path = "visual_interaction_breadcrumb_tests/breadcrumb_assert_state.rs"]
mod breadcrumb_assert_state;
use breadcrumb_assert_state::{
    assert_bar_token, assert_breadcrumb_focus_updates_state, assert_breadcrumb_hover_updates_state,
};

#[path = "visual_interaction_breadcrumb_tests/breadcrumb_state_route.rs"]
mod breadcrumb_state_route;
use breadcrumb_state_route::breadcrumb_file_target;
