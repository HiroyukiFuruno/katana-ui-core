use std::collections::BTreeMap;

use katana_ui_core::render_model::UiNode;

use katana_ui_core_storybook::{
    Canvas, StoryCatalog, StoryExample, StorybookPanel, StorybookVisual,
};

const MIN_PAGE_PIXELS: usize = 10_000;

const MIN_PRESET_DIFF_PIXELS: usize = 1_000;

const LEGACY_PAGE_COVERAGE: [(&str, &[&str]); 24] = [
    ("01-theme-tokens", &["theme-tokens"]),
    ("02-text", &["text"]),
    ("03-icon", &["icon"]),
    ("04-loading", &["loading-dots", "spinner", "progress-bar"]),
    ("05-svg-button", &["svg-button"]),
    ("06-text-button", &["text-button"]),
    ("07-icon-text-button", &["icon-text-button"]),
    ("08-toggle", &["toggle"]),
    ("09-segmented-toggle", &["segmented-toggle"]),
    ("10-select-box", &["select-box"]),
    ("11-color-swatch", &["color-swatch"]),
    ("12-text-input", &["text-input"]),
    ("13-search-box", &["search-box"]),
    ("14-tooltip", &["tooltip"]),
    ("15-badge", &["badge"]),
    ("16-key-cap", &["key-cap"]),
    ("17-card", &["card"]),
    ("18-accordion", &["accordion"]),
    ("19-split-pane", &["split-pane"]),
    ("20-modal-overlay", &["modal", "modal-overlay"]),
    ("21-popover", &["popover"]),
    ("22-rgba-color-picker", &["color-picker-rgba"]),
    ("23-color-picker-parity", &["color-picker-rgba"]),
    ("24-code-diff", &["code-diff"]),
];

const INTERACTIVE_LEGACY_PAGES: &[&str] = &[
    "theme-tokens",
    "loading-dots",
    "spinner",
    "progress-bar",
    "svg-button",
    "text-button",
    "icon-text-button",
    "toggle",
    "segmented-toggle",
    "select-box",
    "color-swatch",
    "text-input",
    "search-box",
    "tooltip",
    "card",
    "accordion",
    "split-pane",
    "modal",
    "modal-overlay",
    "popover",
    "color-picker-rgba",
    "code-diff",
];

#[path = "legacy_01_24_catalog_contract/legacy_01_24.rs"]
mod legacy_01_24;
