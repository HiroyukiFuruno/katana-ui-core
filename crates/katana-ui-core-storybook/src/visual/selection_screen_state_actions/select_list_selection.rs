use super::{
    MAX_SELECTION_SCROLL_OFFSET, SelectionScreenState, SelectionScreenUpdate, select_state,
};

impl SelectionScreenState {
    pub(super) fn hover_select(&mut self) -> SelectionScreenUpdate {
        let result = self.apply_core_select_hover();
        self.select_hovered = result.after.hovered;
        SelectionScreenUpdate::new("select_hover", "hover_start", "hover=true")
    }

    pub(super) fn keyboard_select(&mut self) -> SelectionScreenUpdate {
        let result = self.apply_core_select_selected(1);
        if result.handled {
            self.select_open = result.after.open;
            self.select_selected_index = Some(result.after.selected_index);
        }
        SelectionScreenUpdate::new(
            "select_keyboard_select",
            "select_box_selected",
            select_state(1),
        )
    }

    pub(super) fn reset_select(&mut self) -> SelectionScreenUpdate {
        self.select_open = false;
        self.select_selected_index = None;
        SelectionScreenUpdate::new("select_reset", "select_reset", "selected=none")
    }

    pub(super) fn hover_selection_list(&mut self) -> SelectionScreenUpdate {
        let result = self.apply_core_selection_list_hover();
        self.selection_list_hovered = result.after.hovered;
        SelectionScreenUpdate::new("selection_list_hover", "hover_start", "hover=true")
    }

    pub(super) fn scroll_selection_list(&mut self) -> SelectionScreenUpdate {
        let result = self.apply_core_selection_list_scroll();
        if result.handled {
            self.selection_list_scroll_offset =
                (self.selection_list_scroll_offset + 1).min(MAX_SELECTION_SCROLL_OFFSET);
        }
        SelectionScreenUpdate::new(
            "selection_list_scroll",
            "scroll_by",
            match self.selection_list_scroll_offset {
                1 => "scroll=1",
                2 => "scroll=2",
                _ => "scroll=3",
            },
        )
    }

    pub(super) fn reset_selection_list(&mut self) -> SelectionScreenUpdate {
        self.selection_list_selected_index = None;
        self.selection_list_multi_mask = 0;
        self.selection_list_focus_index = None;
        SelectionScreenUpdate::new(
            "selection_list_reset",
            "selection_list_reset",
            "single=none multi=none focus=none",
        )
    }
}
