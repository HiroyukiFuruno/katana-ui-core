use super::{
    ALIGN_CENTER_PAGE, COLUMN_PAGE, GRID_PAGE, LayoutStoryAction, LayoutStoryState,
    LayoutStoryUpdate, ROW_PAGE, SELECTED_CELL_INDEX, STACK_PAGE, STACK_TOP_INDEX,
    align_center_contract, is_live_layout_page, layout_alignment_for, layout_page,
};

#[path = "layout_operation_state_grouped.rs"]
mod grouped;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_options_reject_non_layout_pages_and_unknown_settings() {
        let mut state = LayoutStoryState::default();

        assert_eq!(None, state.apply_option("button", "axis"));
        assert_eq!(None, state.apply_option(ROW_PAGE, "unknown"));
    }
}

#[path = "layout_operation_state/apply_focus_resize.rs"]
mod apply_focus_resize;

#[path = "layout_operation_state/apply_stack_option.rs"]
mod apply_stack_option;
