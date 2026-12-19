use super::{
    StorybookWindowState, layout_operation, preview_detail, scroll_area_operation,
    theme_tokens_operation,
};

pub(in super::super) fn apply_panel_resize_for_audit(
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

pub(in super::super) fn apply_row_resize_for_audit(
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

pub(in super::super) fn apply_column_resize_for_audit(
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

pub(in super::super) fn apply_stack_resize_for_audit(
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

pub(in super::super) fn apply_grid_resize_for_audit(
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

pub(in super::super) fn apply_align_center_resize_for_audit(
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

pub(in super::super) fn apply_theme_tokens_resize_for_audit(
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

pub(in super::super) fn apply_scroll_area_scroll_for_audit(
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

pub(in super::super) fn apply_scroll_area_resize_for_audit(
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
