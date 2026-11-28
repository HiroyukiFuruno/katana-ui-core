use super::{LayoutStoryState, LayoutStoryUpdate};

pub(super) fn row_hover(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_row_operation("row_hover", "hover_start", "hover=row")
}

pub(super) fn row_keyboard(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_row_operation(
        "row_keyboard_align",
        "layout_changed",
        "keyboard=align-center",
    )
}

pub(super) fn column_hover(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_column_operation("column_hover", "hover_start", "hover=column")
}

pub(super) fn column_keyboard(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_column_operation(
        "column_keyboard_align",
        "layout_changed",
        "keyboard=align-center",
    )
}

pub(super) fn stack_hover(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_stack_operation("stack_hover", "hover_start", "hover=stack")
}

pub(super) fn stack_keyboard(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_stack_operation(
        "stack_keyboard_reorder",
        "z_order_changed",
        "keyboard=z-order",
    )
}

pub(super) fn grid_hover(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_grid_operation("grid_hover", "hover_start", "hover=grid")
}

pub(super) fn grid_keyboard(state: &mut LayoutStoryState) -> LayoutStoryUpdate {
    state.apply_grid_operation(
        "grid_keyboard_select",
        "grid_cell_selected",
        "keyboard=cell",
    )
}
