use super::{
    ALIGN_CENTER_PAGE, COLUMN_PAGE, GRID_PAGE, LayoutStoryState, LayoutStoryUpdate, ROW_PAGE,
    SELECTED_CELL_INDEX, align_center_contract,
};

impl LayoutStoryState {
    pub(super) fn apply_row_operation(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = ROW_PAGE;
        self.alignment = "alignment=center";
        self.callback = "callback=row";
        if action == "row_hover" {
            self.hovered = true;
        }
        LayoutStoryUpdate::new(action, event, state)
    }

    pub(super) fn apply_row_focus(&mut self) -> LayoutStoryUpdate {
        self.page = ROW_PAGE;
        self.alignment = "alignment=center";
        self.callback = "callback=row-focus";
        self.focused = true;
        LayoutStoryUpdate::new("row_focus", "focus", "focus=row")
    }

    pub(super) fn apply_row_resize(&mut self) -> LayoutStoryUpdate {
        self.page = ROW_PAGE;
        self.alignment = "overflow=scroll";
        self.callback = "callback=row-resize";
        self.resized = true;
        LayoutStoryUpdate::new("row_resize", "layout_resized", "resize=row")
    }

    pub(super) fn apply_column_operation(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = COLUMN_PAGE;
        self.alignment = "alignment=center";
        self.callback = "callback=column";
        if action == "column_hover" {
            self.hovered = true;
        }
        LayoutStoryUpdate::new(action, event, state)
    }

    pub(super) fn apply_column_focus(&mut self) -> LayoutStoryUpdate {
        self.page = COLUMN_PAGE;
        self.alignment = "alignment=center";
        self.callback = "callback=column-focus";
        self.focused = true;
        LayoutStoryUpdate::new("column_focus", "focus", "focus=column")
    }

    pub(super) fn apply_column_resize(&mut self) -> LayoutStoryUpdate {
        self.page = COLUMN_PAGE;
        self.alignment = "overflow=scroll";
        self.callback = "callback=column-resize";
        self.resized = true;
        LayoutStoryUpdate::new("column_resize", "layout_resized", "resize=column")
    }

    pub(super) fn apply_grid_focus(&mut self) -> LayoutStoryUpdate {
        self.page = GRID_PAGE;
        self.selected_index = SELECTED_CELL_INDEX;
        self.callback = "callback=grid-focus";
        self.focused = true;
        LayoutStoryUpdate::new("grid_focus", "focus", "focus=grid")
    }

    pub(super) fn apply_grid_resize(&mut self) -> LayoutStoryUpdate {
        self.page = GRID_PAGE;
        self.selected_index = SELECTED_CELL_INDEX;
        self.callback = "callback=grid-resize";
        self.resized = true;
        LayoutStoryUpdate::new("grid_resize", "layout_resized", "resize=grid")
    }

    pub(super) fn apply_align_center_operation(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> LayoutStoryUpdate {
        self.page = ALIGN_CENTER_PAGE;
        self.alignment = align_center_contract();
        self.callback = "callback=align-center";
        if action == "align_center_hover" {
            self.hovered = true;
        }
        LayoutStoryUpdate::new(action, event, state)
    }

    pub(super) fn apply_align_center_focus(&mut self) -> LayoutStoryUpdate {
        self.page = ALIGN_CENTER_PAGE;
        self.alignment = align_center_contract();
        self.callback = "callback=align-center-focus";
        self.focused = true;
        LayoutStoryUpdate::new("align_center_focus", "focus", "focus=center")
    }

    pub(super) fn apply_align_center_resize(&mut self) -> LayoutStoryUpdate {
        self.page = ALIGN_CENTER_PAGE;
        self.alignment = align_center_contract();
        self.callback = "callback=align-center-resize";
        self.resized = true;
        LayoutStoryUpdate::new("align_center_resize", "layout_resized", "resize=center")
    }
}
