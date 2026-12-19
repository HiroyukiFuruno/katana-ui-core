use super::{
    FileTree, FileTreeAction, FileTreeHitTestInput, FileTreeState, StorybookScreenState,
    TREE_FILE_ID, TREE_NESTED_FILE_ID, TREE_ROW_TEXT_HIT_X, TREE_SCROLL_OFFSET,
    TREE_VIEWPORT_WIDTH, UiAction, tree_items, tree_static_id,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_tree_view_keyboard_select(&mut self) {
        if !self.button_focused {
            self.last_action = "tree_keyboard_without_focus";
            self.last_event = "tree_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        let actions = [UiAction::set_value(
            "tree-view".into(),
            TREE_FILE_ID.to_string(),
        )];
        assert_eq!(Some(TREE_FILE_ID), FileTree::selected_item_id(&actions));
        self.tree_view_selected_id = TREE_FILE_ID;
        self.tree_view_focused_id = "";
        self.last_action = "tree_keyboard_select";
        self.last_event = "tree_selected";
        self.last_setting = "tree.keyboard";
        self.last_setting_value = TREE_FILE_ID;
        self.state_label = "selected=katana/a.md";
    }

    pub(in crate::visual) fn register_tree_view_pointer_click(
        &mut self,
        pointer_x: usize,
        pointer_y: usize,
    ) {
        let Some(target) = FileTree::hit_target_with_state(
            &tree_items(),
            &FileTreeState::default(),
            FileTreeHitTestInput {
                pointer_x: u32::try_from(pointer_x).unwrap_or(u32::MAX),
                pointer_y: tree_core_pointer_y(pointer_y, self.tree_view_scroll_offset),
                scroll_offset_y: self.tree_view_scroll_offset,
            },
            TREE_VIEWPORT_WIDTH,
        ) else {
            self.last_action = "tree_click_miss";
            self.last_event = "tree_click_ignored";
            self.state_label = "tree=miss";
            return;
        };
        self.action_count += 1;
        self.apply_tree_view_action(target.action);
    }

    pub(super) fn apply_tree_view_action(&mut self, action: FileTreeAction) {
        match action {
            FileTreeAction::SelectFile { file_id } => {
                self.tree_view_selected_id = tree_static_id(&file_id);
                self.last_action = "tree_select_file";
                self.last_event = "tree_selected";
                self.last_setting = "tree.selected";
                self.last_setting_value = self.tree_view_selected_id;
                self.state_label = "selected=katana/nested/b.md";
            }
            FileTreeAction::ToggleDirectory { directory_id } => {
                self.last_action = "tree_click_toggle";
                self.last_event = "tree_toggled";
                self.last_setting = "tree.toggle";
                self.last_setting_value = tree_static_id(&directory_id);
                self.state_label = "open=false";
            }
            FileTreeAction::FocusItem { item_id } => {
                self.last_action = "tree_focus_item";
                self.last_event = "tree_item_focused";
                self.last_setting = "tree.focus";
                self.last_setting_value = tree_static_id(&item_id);
                self.tree_view_focused_id = self.last_setting_value;
                self.state_label = "focus=katana/a.md";
            }
            FileTreeAction::None => {
                self.last_action = "tree_click_miss";
                self.last_event = "tree_click_ignored";
                self.state_label = "tree=miss";
            }
        }
    }

    pub(in crate::visual) fn register_tree_view_scroll_retention(&mut self) {
        self.action_count += 1;
        self.tree_view_scroll_offset = TREE_SCROLL_OFFSET;
        let target = FileTree::hit_target_with_state(
            &tree_items(),
            &FileTreeState::default(),
            FileTreeHitTestInput {
                pointer_x: TREE_ROW_TEXT_HIT_X,
                pointer_y: 1,
                scroll_offset_y: TREE_SCROLL_OFFSET,
            },
            TREE_VIEWPORT_WIDTH,
        );
        assert_eq!(
            Some((
                &FileTreeAction::SelectFile {
                    file_id: TREE_NESTED_FILE_ID.to_string(),
                },
                0
            )),
            target
                .as_ref()
                .map(|target| (&target.action, target.rect.y)),
            "the retained tree scroll offset must expose the nested file at the top"
        );
        self.last_action = "tree_scroll_retained";
        self.last_event = "tree_scroll_offset_kept";
        self.last_setting = "tree.scroll";
        self.last_setting_value = "96";
        self.state_label = "scroll=retained";
    }
}

pub(super) fn tree_core_pointer_y(visual_pointer_y: usize, scroll_offset_y: u32) -> u32 {
    let visual_row = visual_pointer_y.saturating_sub(crate::visual::dedicated_dod_metrics::PX_6)
        / crate::visual::dedicated_dod_molecule_tree_parts::ROW_HEIGHT;
    let row_offset =
        (visual_row as u32).saturating_mul(katana_ui_core::molecule::TreeView::row_height());
    if scroll_offset_y == 0 {
        return katana_ui_core::molecule::TreeView::row_height()
            .saturating_add(1)
            .saturating_add(row_offset);
    }
    row_offset.saturating_add(1)
}
