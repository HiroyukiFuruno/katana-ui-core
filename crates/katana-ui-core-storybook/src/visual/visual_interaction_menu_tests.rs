use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{
    StorybookVisual, dedicated_dod_molecule_menu, palette, preview_detail, render,
    storybook_ui_option_contract,
};

use crate::StoryCatalog;

use crate::catalog::StoryPresetLabels;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "menu";

const MENU_ITEMS_PRESET: usize = 0;

const SHORTCUT_PRESET: usize = 1;

const DISABLED_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const ROW_X: usize = 36;

const FIRST_ROW_Y: usize = 38;

const ROW_SAMPLE_OFFSET: usize = 4;

const PRIMARY_INSTANCE: &str = "menu.primary";

const SECONDARY_INSTANCE: &str = "menu.secondary";

#[path = "visual_interaction_menu_tests/menu_click_row.rs"]
mod menu_click_row;

#[path = "visual_interaction_menu_tests/menu_state_action.rs"]
mod menu_state_action;
use menu_state_action::{click_first_row, menu_state};
