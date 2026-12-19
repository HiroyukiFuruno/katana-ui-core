use super::{
    CANVAS_REQUIRED_PAGES, INTERACTIVE_RUNTIME_PAGES, MIN_CHILDREN_NODE, MIN_COMMAND_PALETTE_NODE,
    MIN_COMPOSITE_NODE, MIN_SINGLE_NODE, StoryRequirements,
};

impl StoryRequirements {
    pub(crate) fn required_pages() -> &'static [&'static str] {
        CANVAS_REQUIRED_PAGES
    }

    pub(crate) fn interactive_runtime_pages() -> &'static [&'static str] {
        INTERACTIVE_RUNTIME_PAGES
    }

    pub(crate) fn minimum_nodes_for(page: &str) -> usize {
        if single_node_page(page) {
            return MIN_SINGLE_NODE;
        }
        if child_node_page(page) {
            return MIN_CHILDREN_NODE;
        }
        if composite_node_page(page) {
            return MIN_COMPOSITE_NODE;
        }
        if page == "command-palette" {
            return MIN_COMMAND_PALETTE_NODE;
        }
        MIN_CHILDREN_NODE
    }
}

pub(super) fn single_node_page(page: &str) -> bool {
    matches!(
        page,
        "text"
            | "icon"
            | "divider"
            | "spacer"
            | "key-cap"
            | "loading-dots"
            | "spinner"
            | "progress-bar"
            | "color-swatch"
            | "toggle"
            | "slide-control"
            | "chip"
            | "shortcut-combo"
            | "skeleton"
            | "virtualization"
            | "motion"
            | "button"
            | "text-button"
            | "svg-button"
            | "icon-text-button"
            | "text-input"
            | "text-area"
            | "checkbox"
            | "radio"
            | "badge",
    )
}

pub(super) fn child_node_page(page: &str) -> bool {
    matches!(
        page,
        "card"
            | "tooltip"
            | "modal"
            | "popover"
            | "hover-card"
            | "empty-state"
            | "row"
            | "column"
            | "stack"
            | "grid"
            | "scroll-area"
            | "split-pane"
            | "align-center"
            | "banner"
            | "shortcut-cheatsheet"
            | "skeleton-cluster"
            | "collapsible-panel"
            | "startup-state-panel",
    )
}

pub(super) fn composite_node_page(page: &str) -> bool {
    matches!(
        page,
        "list"
            | "menu"
            | "context-menu"
            | "tabs"
            | "toolbar"
            | "form-field"
            | "breadcrumb"
            | "accordion"
            | "code-diff"
            | "color-picker-rgba"
            | "combo-box"
            | "dynamic-array-editor"
            | "menu-button"
            | "modal-overlay"
            | "notification-toast"
            | "search-box"
            | "search-control-strip"
            | "segmented-toggle"
            | "select-box"
            | "selection-list"
            | "side-menu"
            | "status-bar"
            | "toast-stack-manager"
            | "settings-list"
            | "window-control-button-group"
            | "attachment-chip"
            | "chip-group"
            | "diagnostics-list"
            | "tree-view"
            | "drag-and-drop"
            | "closeable-tab-strip"
            | "panel"
            | "theme-tokens",
    )
}
