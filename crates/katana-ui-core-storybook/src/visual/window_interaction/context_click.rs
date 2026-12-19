use super::StorybookWindowState;

use crate::visual::dedicated_closeable_tab_strip;

use crate::visual::dedicated_context_menu_popup::{self, ContextMenuPreviewCommand};

use crate::visual::dedicated_menu_button;

use crate::visual::dedicated_tabs;

use crate::visual::layout_metrics::LayoutRect;

use crate::visual::preview_detail;

use crate::visual::screen_state_tabs::TabsContextMenuCommand;

use crate::visual::window_interaction::collapsible_panel_state::CollapsiblePanelStoryAction;

const DISABLED_PRESET_INDEX: usize = 2;

pub(super) fn tabs_context_command_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<TabsContextMenuCommand> {
    if state.selected_page == "closeable-tab-strip" {
        let component = preview_detail::component_action_hit_rect("closeable-tab-strip");
        return dedicated_closeable_tab_strip::context_menu_command_at(
            component.x,
            component.y,
            x,
            y,
            &state.screen_state.tabs,
        );
    }
    if state.selected_page != "tabs" {
        return None;
    }
    let component = preview_detail::component_action_hit_rect("tabs");
    dedicated_tabs::context_menu_command_at(
        component.x,
        component.y,
        x,
        y,
        &state.screen_state.tabs,
    )
}

pub(super) fn context_menu_command_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<ContextMenuPreviewCommand> {
    if state.selected_page != "context-menu" {
        return None;
    }
    let component = preview_detail::component_action_hit_rect("context-menu");
    let submenu_open = state.screen_state.state_label == "context_menu.submenu=[2]";
    dedicated_context_menu_popup::command_at(component.x, component.y, x, y, submenu_open)
}

fn tabs_group_context_target(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<(String, LayoutRect)> {
    let component = preview_detail::component_action_hit_rect("tabs");
    if !component.contains(x, y) {
        return None;
    }
    dedicated_tabs::group_hit_at(component.x, component.y, x, y, &state.screen_state.tabs)
}

fn tabs_context_target(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<(String, LayoutRect)> {
    let component = preview_detail::component_action_hit_rect("tabs");
    if !component.contains(x, y) {
        return None;
    }
    dedicated_tabs::tab_hit_at(component.x, component.y, x, y, &state.screen_state.tabs)
}

#[cfg(test)]
#[path = "context_click/tests.rs"]
mod tests;

#[path = "context_click/context_tab_apply.rs"]
mod context_tab_apply;
pub(super) use context_tab_apply::apply_context_click;

#[cfg(test)]
use context_tab_apply::{
    closeable_tab_strip_context_target, closeable_tab_strip_group_context_target,
};
