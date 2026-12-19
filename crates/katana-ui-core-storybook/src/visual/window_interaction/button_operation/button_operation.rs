use super::{
    StorybookButtonOperation, StorybookWindowState, apply_operation, binary_choice_operation,
    breadcrumb_operation, color_picker_operation, common_operation, diagnostics_list_operation,
    drag_and_drop_operation, dynamic_array_editor_operation, is_button_page, layout_operation,
    menu_operation, scroll_area_operation, selection_operation, settings_list_operation,
    settings_operation, split_pane_operation, status_bar_operation, tabs_operation,
    text_area_operation, text_input_operation, theme_tokens_operation, toolbar_operation,
};

impl StorybookButtonOperation {
    pub(in super::super) fn apply(self, state: &mut StorybookWindowState) -> bool {
        apply_operation::apply(self, state)
    }
}

pub(in super::super) fn button_operation_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<StorybookButtonOperation> {
    common_operation::theme_operation_at(x, y)
        .or_else(|| common_operation::preset_operation_at(state, x, y))
        .or_else(|| selection_operation::SelectionOperation::operation_at(state, x, y))
        .or_else(|| menu_operation::operation_at(state, x, y))
        .or_else(|| binary_choice_operation::operation_at(state.selected_page, x, y))
        .or_else(|| common_operation::panel_operation_at(state.selected_page, x, y))
        .or_else(|| {
            color_picker_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::ColorPicker)
        })
        .or_else(|| {
            diagnostics_list_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::DiagnosticsList)
        })
        .or_else(|| {
            drag_and_drop_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::DragAndDrop)
        })
        .or_else(|| {
            dynamic_array_editor_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::DynamicArrayEditor)
        })
        .or_else(|| {
            layout_operation::operation_at(state, x, y).map(StorybookButtonOperation::Layout)
        })
        .or_else(|| {
            scroll_area_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::ScrollArea)
        })
        .or_else(|| {
            settings_list_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::SettingsList)
        })
        .or_else(|| {
            split_pane_operation::SplitPaneHit::operation_at(state, x, y)
                .map(StorybookButtonOperation::SplitPane)
        })
        .or_else(|| {
            theme_tokens_operation::operation_at(state, x, y)
                .map(StorybookButtonOperation::ThemeTokens)
        })
        .or_else(|| breadcrumb_operation::operation_at(state, x, y))
        .or_else(|| text_input_operation::operation_at(state, x, y))
        .or_else(|| text_area_operation::operation_at(state, x, y))
        .or_else(|| tabs_operation::operation_at(state, x, y))
        .or_else(|| status_bar_operation::operation_at(state.selected_page, x, y))
        .or_else(|| toolbar_operation::operation_at(state, x, y))
        .or_else(|| common_operation::preview_operation_at(state.selected_page, x, y))
        .or_else(|| settings_operation::operation_at(state.selected_page, x, y))
}

pub(in super::super) fn uses_clickable_preview_cursor(page: &str) -> bool {
    is_button_page(page) || page == "menu-button"
}
