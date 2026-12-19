use super::{
    CollapsiblePanelStoryAction, DiagnosticsListStoryAction, DragAndDropAction, LayoutStoryAction,
    ScrollAreaStoryAction, SplitPaneStoryAction, StorybookWindowState, ThemeTokensStoryAction,
    VirtualizationStoryAction, dedicated_breadcrumb, preview_detail,
};

pub(super) fn apply(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    hover_breadcrumb(state, x, y)
        || hover_primary_components(state, x, y)
        || hover_layout_components(state, x, y)
}

fn hover_breadcrumb(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if state.selected_page == "breadcrumb" {
        let component = preview_detail::component_action_hit_rect("breadcrumb");
        if dedicated_breadcrumb::file_crumb_rect(component.x, component.y).contains(x, y) {
            state.screen_state.register_breadcrumb_hover(2);
            return true;
        }
    }
    false
}

fn hover_primary_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !page_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "accordion" => state.screen_state.register_accordion_hover(),
        "code-diff" => state.screen_state.register_code_diff_hover(),
        "collapsible-panel" => state
            .screen_state
            .register_collapsible_panel_action(CollapsiblePanelStoryAction::Hover),
        "virtualization" => state
            .screen_state
            .register_virtualization_action(VirtualizationStoryAction::Hover),
        "diagnostics-list" => state
            .screen_state
            .register_diagnostics_list_action(DiagnosticsListStoryAction::HoverItem),
        "empty-state" => state.screen_state.register_empty_state_hover(),
        "tree-view" => state.screen_state.register_tree_view_hover(),
        "drag-and-drop" => state
            .screen_state
            .register_drag_and_drop_action(DragAndDropAction::HoverTarget),
        "panel" => state.screen_state.register_panel_hover(),
        _ => return false,
    };
    true
}

fn hover_layout_components(state: &mut StorybookWindowState, x: usize, y: usize) -> bool {
    if !page_hit(state, x, y) {
        return false;
    }
    match state.selected_page {
        "row" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::RowHover),
        "column" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::ColumnHover),
        "stack" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::StackHover),
        "grid" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::GridHover),
        "align-center" => state
            .screen_state
            .register_layout_action(LayoutStoryAction::AlignCenterHover),
        "scroll-area" => state
            .screen_state
            .register_scroll_area_action(ScrollAreaStoryAction::Hover),
        "split-pane" => state
            .screen_state
            .register_split_pane_action(SplitPaneStoryAction::Hover),
        "theme-tokens" => state
            .screen_state
            .register_theme_tokens_action(ThemeTokensStoryAction::Hover),
        _ => return false,
    };
    true
}

fn page_hit(state: &StorybookWindowState, x: usize, y: usize) -> bool {
    preview_detail::component_action_hit_rect(state.selected_page).contains(x, y)
}
