use super::{
    ComponentAction, CoreDynamicArrayEditorAction, DEFAULT_ITEM_COUNT, DynamicArrayEditor,
    DynamicArrayEditorAction, DynamicArrayEditorScreenState, DynamicArrayUpdate, FIRST_ROW_INDEX,
    SECOND_ROW_INDEX, UiAction, assert_added, assert_edited, assert_removed, assert_reordered,
    assert_valid, row,
};

impl Default for DynamicArrayEditorScreenState {
    fn default() -> Self {
        Self {
            editor: default_editor(),
            callback_event: "callback=idle",
        }
    }
}

impl DynamicArrayEditorScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: DynamicArrayEditorAction,
    ) -> DynamicArrayUpdate {
        match action {
            DynamicArrayEditorAction::Add => self.add_item(),
            DynamicArrayEditorAction::Remove => self.remove_item(),
            DynamicArrayEditorAction::Reorder => self.reorder_items(),
            DynamicArrayEditorAction::Hover => self.hover_editor(),
            DynamicArrayEditorAction::Focus => self.focus_editor(),
            DynamicArrayEditorAction::KeyboardEdit => self.keyboard_edit_item(),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) -> DynamicArrayUpdate {
        match setting {
            "array.rows" => {
                self.editor = default_editor();
                self.callback_event = "callback=rows";
                DynamicArrayUpdate::new("array_rows_option", "array_changed", "array.rows=3")
            }
            "array.add_remove" => {
                self.add_core_row();
                self.callback_event = "callback=add_remove";
                DynamicArrayUpdate::new("array_add_remove_option", "array_changed", "array.rows=4")
            }
            "array.reorder" => {
                self.reorder_core_rows();
                self.callback_event = "callback=reorder";
                DynamicArrayUpdate::new(
                    "array_reorder_option",
                    "array_changed",
                    "array.order=2,1,3",
                )
            }
            "array.theme_row" => {
                let _ = self.validate_items();
                self.callback_event = "callback=theme";
                DynamicArrayUpdate::new(
                    "array_theme_row_option",
                    "array_callback",
                    "array.theme_row=accent",
                )
            }
            _ => DynamicArrayUpdate::new("array_option_unknown", "array_ignored", "array.rows=3"),
        }
    }

    pub(in crate::visual) fn callback_event(&self) -> &'static str {
        self.callback_event
    }

    pub(super) fn add_item(&mut self) -> DynamicArrayUpdate {
        self.add_core_row();
        self.callback_event = "callback=add";
        DynamicArrayUpdate::new("array_add", "array_changed", "rows=4")
    }

    pub(super) fn remove_item(&mut self) -> DynamicArrayUpdate {
        let events = self
            .editor
            .apply_array_action(CoreDynamicArrayEditorAction::RemoveItem(
                "row-3".to_string(),
            ));
        assert_removed(&events, "row-3");
        self.callback_event = "callback=remove";
        DynamicArrayUpdate::new("array_remove", "array_changed", "rows=2")
    }

    pub(super) fn reorder_items(&mut self) -> DynamicArrayUpdate {
        self.reorder_core_rows();
        self.callback_event = "callback=reorder";
        DynamicArrayUpdate::new("array_reorder", "array_changed", "order=2,1,3")
    }

    pub(super) fn hover_editor(&mut self) -> DynamicArrayUpdate {
        let result = self
            .editor
            .apply_action(&UiAction::hover(self.editor.state_id().clone(), true));
        assert!(result.handled, "core dynamic array must handle hover");
        self.callback_event = "callback=hover";
        DynamicArrayUpdate::new("array_hover", "array_hovered", "hover=true")
    }

    pub(super) fn focus_editor(&mut self) -> DynamicArrayUpdate {
        let result = self
            .editor
            .apply_action(&UiAction::focus(self.editor.state_id().clone()));
        assert!(result.handled, "core dynamic array must handle focus");
        self.callback_event = "callback=focus";
        DynamicArrayUpdate::new("array_focus", "array_focused", "focus=true")
    }

    pub(super) fn keyboard_edit_item(&mut self) -> DynamicArrayUpdate {
        let events = self
            .editor
            .apply_array_action(CoreDynamicArrayEditorAction::EditItem {
                id: "row-1".to_string(),
                value: "Edited".to_string(),
            });
        assert_edited(&events, "row-1");
        self.callback_event = "callback=edit";
        DynamicArrayUpdate::new("array_keyboard_edit", "array_changed", "edited=row-1")
    }

    pub(super) fn validate_items(&mut self) -> DynamicArrayUpdate {
        let events = self
            .editor
            .apply_array_action(CoreDynamicArrayEditorAction::Validate);
        assert_valid(&events);
        self.callback_event = "callback=validate";
        DynamicArrayUpdate::new("array_validate", "array_validated", "valid=true")
    }

    pub(super) fn add_core_row(&mut self) {
        if self.editor.items().len() > DEFAULT_ITEM_COUNT {
            return;
        }
        let events = self
            .editor
            .apply_array_action(CoreDynamicArrayEditorAction::AddItem(row(
                "row-4", "Item 4",
            )));
        assert_added(&events, "row-4");
    }

    pub(super) fn reorder_core_rows(&mut self) {
        let events = self
            .editor
            .apply_array_action(CoreDynamicArrayEditorAction::ReorderItem {
                from: SECOND_ROW_INDEX,
                to: FIRST_ROW_INDEX,
            });
        assert_reordered(&events, "row-2");
    }
}

pub(super) fn default_editor() -> DynamicArrayEditor {
    DynamicArrayEditor::new("Rows")
        .add_action("array_add")
        .delete_action("array_remove")
        .reorder_action("array_reorder")
        .edit_action("array_edit")
        .item(row("row-1", "Item 1"))
        .item(row("row-2", "Item 2"))
        .item(row("row-3", "Item 3"))
}
