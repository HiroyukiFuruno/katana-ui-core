use katana_ui_core::render_model::{UiNode, UiNodeKind};

use katana_ui_core::theme::ThemeSnapshot;

use katana_ui_core_storybook::{StoryCatalog, StorybookPanel};

const DETAIL_SECTIONS: &[&str] = &[
    "Preset tabs",
    "Settings",
    "State",
    "Event history",
    "Action history",
    "Requirement status",
];

const GENERIC_PRESET_LABELS: &[&str] = &["default", "interactive", "edge", "theme"];

fn minimum_preset_count(page: &str) -> usize {
    if matches!(
        page,
        "context-menu"
            | "code-diff"
            | "color-picker-rgba"
            | "drag-and-drop"
            | "hover-card"
            | "list"
            | "search-control-strip"
            | "selection-list"
            | "toolbar"
            | "tree-view"
    ) {
        return 5;
    }
    if page == "text-area" {
        return 9;
    }
    if page == "text-input" {
        return 9;
    }
    if page == "popover" {
        return 7;
    }
    if page == "accordion" {
        return 8;
    }
    if page == "command-palette" || page == "split-pane" {
        return 6;
    }
    if page == "attachment-chip" {
        return 5;
    }
    if page == "banner" {
        return 5;
    }
    if page == "toast-stack-manager" {
        return 5;
    }
    if page == "status-bar" {
        return 5;
    }
    if page == "shortcut-combo" || page == "shortcut-cheatsheet" {
        return 5;
    }
    if page == "empty-state" {
        return 5;
    }
    if page == "closeable-tab-strip" {
        return 6;
    }
    if page == "tabs" {
        return 6;
    }
    if page == "skeleton" || page == "skeleton-cluster" {
        return 6;
    }
    if page == "diagnostics-list" {
        return 7;
    }
    if page == "settings-list" {
        return 6;
    }
    if page == "collapsible-panel" || page == "window-control-button-group" {
        return 5;
    }
    if page == "modal" || page == "modal-overlay" {
        return 5;
    }
    4
}

#[path = "page_contract_materialization/are_contract_storybook.rs"]
mod are_contract_storybook;
