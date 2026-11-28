#[path = "screen_state_preview_action/specialized.rs"]
mod specialized;

use super::{
    CollapsiblePanelStoryAction, SideMenuScreenAction, StorybookInteractionSpec,
    StorybookScreenState, ThemeTokensStoryAction, VirtualizationStoryAction,
};
use crate::visual::screen_state_search_control::SearchControlScreenAction;
use crate::visual::screen_state_segmented_toggle::SegmentedToggleScreenAction;
use crate::visual::search_box_screen_state::SearchBoxScreenAction;
use crate::visual::selection_screen_state::SelectionScreenAction;

impl StorybookScreenState {
    pub(in crate::visual) fn register_preview_action(&mut self, page: &str) {
        if self.try_preview_basic(page)
            || self.try_preview_navigation(page)
            || self.try_preview_disclosure(page)
            || self.try_preview_documents(page)
            || self.try_preview_overlays(page)
            || self.try_preview_feedback(page)
        {
            return;
        }
        self.action_count += 1;
        let spec = StorybookInteractionSpec::for_page(page);
        self.last_action = spec.action;
        self.last_event = spec.event;
        self.state_label = spec.state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREVIEW_ROUTES: &[&str] = &[
        "checkbox",
        "radio",
        "toggle",
        "progress-bar",
        "panel",
        "tabs",
        "breadcrumb",
        "breadcrumb-hover",
        "breadcrumb-focus",
        "breadcrumb-keyboard",
        "accordion",
        "accordion-hover",
        "accordion-focus",
        "accordion-keyboard",
        "accordion-disabled",
        "accordion-group",
        "code-diff",
        "code-diff-hover",
        "code-diff-focus",
        "code-diff-keyboard",
        "code-diff-scroll-sync",
        "theme-tokens-hover",
        "theme-tokens-focus",
        "theme-tokens-keyboard",
        "theme-tokens-resize",
        "collapsible-panel",
        "virtualization",
        "list",
        "tree-view-hover",
        "tree-view-focus",
        "tree-view-keyboard",
        "tree-view-scroll",
        "menu-button",
        "modal-overlay",
        "notification-toast",
        "popover",
        "hover-card",
        "hover-card-hover",
        "hover-card-focus",
        "hover-card-inner-focus",
        "search-box",
        "search-control-strip",
        "segmented-toggle",
        "selection-list",
        "side-menu",
        "shortcut-combo",
        "shortcut-cheatsheet",
        "skeleton-cluster",
        "motion",
        "window-control-button-group",
        "startup-state-panel",
        "attachment-chip",
        "chip-group",
        "empty-state",
        "empty-state-hover",
        "empty-state-focus",
        "empty-state-keyboard",
        "fallback-route",
    ];

    #[test]
    fn preview_action_routes_cover_every_specialized_and_fallback_route() {
        for route in PREVIEW_ROUTES {
            let mut state = StorybookScreenState::default();
            state.register_preview_action(route);
            assert_ne!(state.last_action, "none", "route {route}");
            assert_ne!(state.last_event, "none", "route {route}");
            assert_ne!(state.state_label, "idle", "route {route}");
        }
    }
}
