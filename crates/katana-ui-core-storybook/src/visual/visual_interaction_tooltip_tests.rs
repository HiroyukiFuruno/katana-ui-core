use super::interaction_spec::StorybookInteractionSpec;

use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at,
};

use super::window_interaction::{
    StorybookWindowState, apply_hover_at, focus_clickable_at_for_audit,
};

use super::{StorybookVisual, palette, preview_detail, render, storybook_ui_option_contract};

use crate::StoryCatalog;

use crate::catalog::StoryPresetLabels;

use crate::test_assert::KucTestExpect;

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const LIGHT_THEME: &str = "light";

const PAGE: &str = "tooltip";

const ANCHOR_PRESET: usize = 0;

const HOVER_PRESET: usize = 1;

const EDGE_PRESET: usize = 2;

const THEME_PRESET: usize = 3;

const REQUIRED_PRESET_COUNT: usize = 4;

const REQUIRED_OPTION_COUNT: usize = 4;

const BODY_DIFF_THRESHOLD: usize = 80;

const BUBBLE_X: usize = 112;

const BUBBLE_Y: usize = 34;

const BUBBLE_WIDTH: usize = 132;

const BUBBLE_HEIGHT: usize = 26;

const BUBBLE_SAMPLE_OFFSET: usize = 8;

const ANCHOR_X: usize = 134;

const ANCHOR_Y: usize = 72;

const ANCHOR_WIDTH: usize = 80;

const ANCHOR_HEIGHT: usize = 22;

#[path = "visual_interaction_tooltip_tests/tooltip_hover_state.rs"]
mod tooltip_hover_state;
use tooltip_hover_state::render_state;

#[path = "visual_interaction_tooltip_tests/tooltip_hover_anchor.rs"]
mod tooltip_hover_anchor;
use tooltip_hover_anchor::page_state;
