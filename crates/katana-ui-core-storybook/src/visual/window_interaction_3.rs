pub(super) fn apply_panel_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "panel" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("panel").contains(x, y) {
        return false;
    }
    state.screen_state.register_panel_resize();
    true
}

pub(super) fn apply_row_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "row" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("row").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_layout_action(layout_operation::LayoutStoryAction::RowResize);
    true
}

pub(super) fn apply_column_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "column" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("column").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_layout_action(layout_operation::LayoutStoryAction::ColumnResize);
    true
}

pub(super) fn apply_stack_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "stack" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("stack").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_layout_action(layout_operation::LayoutStoryAction::StackResize);
    true
}

pub(super) fn apply_grid_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "grid" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("grid").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_layout_action(layout_operation::LayoutStoryAction::GridResize);
    true
}

pub(super) fn apply_align_center_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "align-center" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("align-center").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_layout_action(layout_operation::LayoutStoryAction::AlignCenterResize);
    true
}

pub(super) fn apply_theme_tokens_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "theme-tokens" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("theme-tokens").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_theme_tokens_action(theme_tokens_operation::ThemeTokensStoryAction::Resize);
    true
}

pub(super) fn apply_scroll_area_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "scroll-area" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("scroll-area").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_scroll_area_action(scroll_area_operation::ScrollAreaStoryAction::Scroll);
    true
}

pub(super) fn apply_scroll_area_drag_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "scroll-area" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("scroll-area").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_scroll_area_action(scroll_area_operation::ScrollAreaStoryAction::Drag);
    true
}

pub(super) fn apply_scroll_area_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "scroll-area" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("scroll-area").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_scroll_area_action(scroll_area_operation::ScrollAreaStoryAction::Resize);
    true
}

pub(super) fn apply_split_pane_drag_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "split-pane" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("split-pane").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_split_pane_action(split_pane_operation::SplitPaneStoryAction::Drag);
    true
}

pub(super) fn apply_split_pane_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "split-pane" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("split-pane").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_split_pane_action(split_pane_operation::SplitPaneStoryAction::Resize);
    true
}

pub(super) fn apply_list_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "list" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("list").contains(x, y) {
        return false;
    }
    state.screen_state.register_list_scroll();
    true
}

pub(super) fn apply_select_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "select-box" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("select-box").contains(x, y) {
        return false;
    }
    state.screen_state.register_selection_action(
        crate::visual::selection_screen_state::SelectionScreenAction::SelectScroll,
    );
    true
}

pub(super) fn apply_selection_list_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "selection-list" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("selection-list").contains(x, y) {
        return false;
    }
    state.screen_state.register_selection_action(
        crate::visual::selection_screen_state::SelectionScreenAction::SelectionListScroll,
    );
    true
}

pub(super) fn apply_tree_view_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "tree-view" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("tree-view").contains(x, y) {
        return false;
    }
    scroll_operation::apply_scroll_delta_at(state, x, y, -1.0)
}
