use super::visual_interaction_test_support::{
    assert_clicked_page_changes_body, assert_settings_page_changes_body, component_body_pixel_diff,
    pixel_at, require_some,
};

use super::{StorybookVisual, palette, preview_detail};

use katana_ui_core::theme::ThemeSnapshot;

const DARK_THEME: &str = "dark";

const CHECKBOX_PAGE: &str = "checkbox";

const RADIO_PAGE: &str = "radio";

const THEME_PAGE: &str = "theme-tokens";

const TEXT_PAGE: &str = "text";

const ICON_PAGE: &str = "icon";

const DIVIDER_PAGE: &str = "divider";

const SPACER_PAGE: &str = "spacer";

const LOADING_DOTS_PAGE: &str = "loading-dots";

const SPINNER_PAGE: &str = "spinner";

const PROGRESS_PAGE: &str = "progress-bar";

const KEY_CAP_PAGE: &str = "key-cap";

const INPUT_PAGE: &str = "text-input";

const SEARCH_PAGE: &str = "search-box";

const SELECT_BOX_PAGE: &str = "select-box";

const SEGMENTED_PAGE: &str = "segmented-toggle";

const COLOR_SWATCH_PAGE: &str = "color-swatch";

const TOOLTIP_PAGE: &str = "tooltip";

const POPOVER_PAGE: &str = "popover";

const ACCORDION_PAGE: &str = "accordion";

const SPLIT_PANE_PAGE: &str = "split-pane";

const MODAL_PAGE: &str = "modal";

const MODAL_OVERLAY_PAGE: &str = "modal-overlay";

const COLOR_PICKER_PAGE: &str = "color-picker-rgba";

const CODE_DIFF_PAGE: &str = "code-diff";

const BADGE_PAGE: &str = "badge";

const CARD_PAGE: &str = "card";

const TOGGLE_PAGE: &str = "toggle";

const TREE_VIEW_PAGE: &str = "tree-view";

const DEFAULT_PRESET: usize = 0;

const CHECKED_PRESET: usize = 1;

const EDGE_PRESET: usize = 2;

const DISABLED_PRESET: usize = 2;

const COMPONENT_BODY_DIFF_THRESHOLD: usize = 80;

const TREE_SCROLL_TRACK_X_OFFSET: usize = 186;

const TREE_SCROLL_TRACK_Y_OFFSET: usize = 32;

const TREE_SCROLL_THUMB_EDGE_OFFSET: usize = 24;

const TEXT_SURFACE_SAMPLE_X_OFFSET: usize = 256;

const TEXT_SURFACE_SAMPLE_Y_OFFSET: usize = 38;

const THEME_BACKGROUND_SAMPLE_X_OFFSET: usize = 52;

const THEME_BACKGROUND_SAMPLE_Y_OFFSET: usize = 53;

const BRIGHT_PIXEL_THRESHOLD: u32 = 180;

const RED_SHIFT: u32 = 16;

const GREEN_SHIFT: u32 = 8;

const BLUE_SHIFT: u32 = 0;

const CHANNEL_MASK: u32 = 0xff;

const LUMINANCE_RED_WEIGHT: u32 = 299;

const LUMINANCE_GREEN_WEIGHT: u32 = 587;

const LUMINANCE_BLUE_WEIGHT: u32 = 114;

const LUMINANCE_SCALE: u32 = 1000;

#[path = "visual_interaction_tests/distinct_presets_render.rs"]
mod distinct_presets_render;

#[path = "visual_interaction_tests/light_theme_bright.rs"]
mod light_theme_bright;
