use super::interaction_spec::StorybookInteractionSpec;

use super::render_context::ScenarioContext;

use super::screen_state::StorybookScreenState;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{StorybookVisual, palette, preview_detail, storybook_ui_option_contract};

use crate::catalog::StoryPresetLabels;

use katana_ui_core::atom::ProgressBar;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::render_model::{UiNode, UiProgressMode};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "progress-bar";

const DEFAULT_PRESET: usize = 0;

const CHANGE_PRESET: usize = 1;

const EMPTY_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const SIZE_PRESET: usize = 8;

const REQUIRED_PRESET_COUNT: usize = 9;

const REQUIRED_OPTION_COUNT: usize = 9;

const BODY_DIFF_THRESHOLD: usize = 80;

const SAMPLE_X_OFFSET: usize = 24;

const SAMPLE_Y_OFFSET: usize = 48;

const PROGRESS_BLOCK_COUNT: usize = 4;

const PROGRESS_LABEL_COUNT: usize = 3;

const TRACK_INDEX: usize = 0;

const VALUE_INDEX: usize = 1;

const COMPONENT_LABEL_INDEX: usize = 0;

const PERCENT_LABEL_INDEX: usize = 1;

const ACTION_PERCENT: u8 = 82;

const CORE_PROGRESS_TRACK_WIDTH: usize = 244;

const PERCENT_SCALE: usize = 100;

const PROGRESS_PERCENT_SETTING_INDEX: usize = 1;

const PROGRESS_LABEL_SETTING_INDEX: usize = 3;

#[path = "visual_interaction_progress_bar_tests/bar_progress_core.rs"]
mod bar_progress_core;

#[path = "visual_interaction_progress_bar_tests/progress_bar_width.rs"]
mod progress_bar_width;
use progress_bar_width::{progress_labels, progress_labels_for_screen_state};
