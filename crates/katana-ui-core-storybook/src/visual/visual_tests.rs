use super::{
    Canvas, StorybookVisual, layout_metrics, navigation_tree, palette, panel_scroll_state,
    preset_tab_scroll, preview, preview_contract, preview_detail, render, screen_state,
};

use crate::catalog::StoryPresetLabels;

use crate::requirements::StoryRequirements;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::theme::ThemeSnapshot;

use std::collections::BTreeMap;

const ACTIVE_TAB_SAMPLE_X_OFFSET: usize = layout_metrics::PRESET_WIDTH / 2;

const ACTIVE_TAB_SAMPLE_Y_OFFSET: usize = 1;

const OPERATION_DIFF_THRESHOLD: usize = 8_000;

const OPERATION_DETAIL_DIFF_THRESHOLD: usize = 1_000;

const CANVAS_WIDTH: usize = 1440;

const CANVAS_HEIGHT: usize = 920;

const MIN_NON_BACKGROUND_PIXELS: usize = 10_000;

const EDGE_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const PREVIEW_SIGNATURE_SEED: u64 = 17;

const PREVIEW_SIGNATURE_PRIME: u64 = 1_099_511_628_211;

const LEGACY_DOD_PREVIEW_PAGES: &[&str] = &[
    "theme-tokens",
    "text",
    "icon",
    "chip",
    "loading-dots",
    "spinner",
    "button",
    "text-button",
    "svg-button",
    "icon-text-button",
    "toggle",
    "segmented-toggle",
    "select-box",
    "color-swatch",
    "text-input",
    "search-box",
    "tooltip",
    "badge",
    "key-cap",
    "card",
    "accordion",
    "split-pane",
    "modal",
    "popover",
    "color-picker-rgba",
    "code-diff",
    "attachment-chip",
    "chip-group",
];

#[path = "visual_tests/preview_storybook_legacy.rs"]
mod preview_storybook_legacy;
use preview_storybook_legacy::selected_detail_pixel_diff;

#[path = "visual_tests/preset_tab_panel.rs"]
mod preset_tab_panel;
use preset_tab_panel::pixel_diff;
