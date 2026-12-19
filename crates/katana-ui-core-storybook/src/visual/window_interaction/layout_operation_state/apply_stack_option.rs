use super::{
    ALIGN_CENTER_PAGE, COLUMN_PAGE, GRID_PAGE, LayoutStoryAction, LayoutStoryState,
    LayoutStoryUpdate, ROW_PAGE, SELECTED_CELL_INDEX, STACK_PAGE, STACK_TOP_INDEX, grouped,
    is_live_layout_page, layout_alignment_for, layout_page,
};

impl LayoutStoryState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: LayoutStoryAction,
    ) -> LayoutStoryUpdate {
        match action {
            LayoutStoryAction::RowAlign => self.apply_layout(ROW_PAGE, "row_align"),
            LayoutStoryAction::RowHover => grouped::row_hover(self),
            LayoutStoryAction::RowFocus => self.apply_row_focus(),
            LayoutStoryAction::RowKeyboard => grouped::row_keyboard(self),
            LayoutStoryAction::RowResize => self.apply_row_resize(),
            LayoutStoryAction::ColumnAlign => self.apply_layout(COLUMN_PAGE, "column_align"),
            LayoutStoryAction::ColumnHover => grouped::column_hover(self),
            LayoutStoryAction::ColumnFocus => self.apply_column_focus(),
            LayoutStoryAction::ColumnKeyboard => grouped::column_keyboard(self),
            LayoutStoryAction::ColumnResize => self.apply_column_resize(),
            LayoutStoryAction::StackReorder => self.apply_stack(),
            LayoutStoryAction::StackHover => grouped::stack_hover(self),
            LayoutStoryAction::StackFocus => self.apply_stack_focus(),
            LayoutStoryAction::StackKeyboard => grouped::stack_keyboard(self),
            LayoutStoryAction::StackResize => self.apply_stack_resize(),
            LayoutStoryAction::GridSelect => self.apply_grid(),
            LayoutStoryAction::GridHover => grouped::grid_hover(self),
            LayoutStoryAction::GridFocus => self.apply_grid_focus(),
            LayoutStoryAction::GridKeyboard => grouped::grid_keyboard(self),
            LayoutStoryAction::GridResize => self.apply_grid_resize(),
            LayoutStoryAction::AlignCenterHover => self.apply_align_center_operation(
                "align_center_hover",
                "hover_start",
                "hover=center",
            ),
            LayoutStoryAction::AlignCenterFocus => self.apply_align_center_focus(),
            LayoutStoryAction::AlignCenterKeyboard => self.apply_align_center_operation(
                "align_center_keyboard_measure",
                "alignment_changed",
                "keyboard=center",
            ),
            LayoutStoryAction::AlignCenterResize => self.apply_align_center_resize(),
        }
    }

    pub(in crate::visual) fn apply_option(
        &mut self,
        page: &str,
        setting: &str,
    ) -> Option<LayoutStoryUpdate> {
        if !is_live_layout_page(page) {
            return None;
        }
        let state = match (page, setting) {
            (ROW_PAGE, "axis") => "row.axis=y",
            (ROW_PAGE, "gap") => "row.gap=large",
            (ROW_PAGE, "alignment") => "row.alignment=center",
            (ROW_PAGE, "overflow") => "row.overflow=scroll",
            (COLUMN_PAGE, "axis") => "column.axis=y",
            (COLUMN_PAGE, "gap") => "column.gap=large",
            (COLUMN_PAGE, "alignment") => "column.alignment=center",
            (COLUMN_PAGE, "overflow") => "column.overflow=scroll",
            (STACK_PAGE, "axis") => "stack.axis=y",
            (STACK_PAGE, "gap") => "stack.gap=large",
            (STACK_PAGE, "alignment") => "stack.alignment=center",
            (STACK_PAGE, "overflow") => "stack.overflow=scroll",
            (GRID_PAGE, "axis") => "grid.axis=y",
            (GRID_PAGE, "gap") => "grid.gap=large",
            (GRID_PAGE, "alignment") => "grid.alignment=center",
            (GRID_PAGE, "overflow") => "grid.overflow=scroll",
            (ALIGN_CENTER_PAGE, "axis") => "align_center.axis=y",
            (ALIGN_CENTER_PAGE, "gap") => "align_center.gap=large",
            (ALIGN_CENTER_PAGE, "alignment") => "align_center.alignment=center",
            (ALIGN_CENTER_PAGE, "overflow") => "align_center.overflow=scroll",
            _ => return None,
        };
        Some(self.apply_layout_option(page, state))
    }

    pub(super) fn apply_layout(
        &mut self,
        page: &'static str,
        action: &'static str,
    ) -> LayoutStoryUpdate {
        let alignment = layout_alignment_for(page);
        self.page = page;
        self.alignment = alignment;
        self.selected_index = 0;
        self.callback = "callback=layout";
        LayoutStoryUpdate::new(action, "layout_changed", alignment)
    }

    pub(super) fn apply_stack(&mut self) -> LayoutStoryUpdate {
        self.page = STACK_PAGE;
        self.selected_index = STACK_TOP_INDEX;
        self.callback = "callback=stack";
        LayoutStoryUpdate::new("stack_reorder", "z_order_changed", "z_order=2")
    }

    pub(super) fn apply_stack_operation(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = STACK_PAGE;
        self.selected_index = STACK_TOP_INDEX;
        self.callback = "callback=stack";
        if action == "stack_hover" {
            self.hovered = true;
        }
        LayoutStoryUpdate::new(action, event, state)
    }

    pub(super) fn apply_stack_focus(&mut self) -> LayoutStoryUpdate {
        self.page = STACK_PAGE;
        self.selected_index = STACK_TOP_INDEX;
        self.callback = "callback=stack-focus";
        self.focused = true;
        LayoutStoryUpdate::new("stack_focus", "focus", "focus=stack")
    }

    pub(super) fn apply_stack_resize(&mut self) -> LayoutStoryUpdate {
        self.page = STACK_PAGE;
        self.selected_index = STACK_TOP_INDEX;
        self.callback = "callback=stack-resize";
        self.resized = true;
        LayoutStoryUpdate::new("stack_resize", "layout_resized", "resize=stack")
    }

    pub(super) fn apply_grid(&mut self) -> LayoutStoryUpdate {
        self.page = GRID_PAGE;
        self.selected_index = SELECTED_CELL_INDEX;
        self.callback = "callback=grid";
        LayoutStoryUpdate::new("grid_select", "grid_cell_selected", "selected=1")
    }

    pub(super) fn apply_grid_operation(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = GRID_PAGE;
        self.selected_index = SELECTED_CELL_INDEX;
        self.callback = "callback=grid";
        if action == "grid_hover" {
            self.hovered = true;
        }
        LayoutStoryUpdate::new(action, event, state)
    }

    pub(super) fn apply_layout_option(
        &mut self,
        page: &str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = layout_page(page);
        self.alignment = state;
        self.callback = "callback=layout-option";
        LayoutStoryUpdate::new("layout_option_changed", "layout_option_changed", state)
    }
}
