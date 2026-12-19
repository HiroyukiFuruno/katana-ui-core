use super::interaction_spec::StorybookInteractionSpec;

use super::screen_state::StorybookScreenState;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{self, StorybookWindowState, apply_click};

use super::{
    StorybookVisual, dedicated_dod_molecule_tree_parts as tree_parts, layout_metrics, palette,
    preview_detail, render, storybook_ui_option_contract,
};

use crate::catalog::StoryPresetLabels;

use crate::visual::canvas::Canvas;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "tree-view";

const FOLDERS_PRESET: usize = 0;

const TOGGLE_PRESET: usize = 1;

const CONTEXT_PRESET: usize = 2;

const THEME_TREE_PRESET: usize = 3;

const VIRTUALIZATION_PRESET: usize = 4;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const TREE_PANEL_X: usize = 14;

const TREE_PANEL_Y: usize = 30;

const TREE_SAMPLE_X_OFFSET: usize = 168;

const TREE_SAMPLE_Y_OFFSET: usize = 62;

const TREE_ROW_LABEL_CLICK_OFFSET: usize = 8;

const SCROLLED_TREE_OFFSET: u32 = 96;

const PRIMARY_INSTANCE: &str = "tree-view.primary";

const SECONDARY_INSTANCE: &str = "tree-view.secondary";

const CONTEXT_MENU_OPTION_INDEX: usize = 3;

#[path = "visual_interaction_tree_view_tests/tree_view_preview.rs"]
mod tree_view_preview;
use tree_view_preview::assert_tree_token;

#[path = "visual_interaction_tree_view_tests/tree_view_state.rs"]
mod tree_view_state;
use tree_view_state::{render_state, tree_state};
