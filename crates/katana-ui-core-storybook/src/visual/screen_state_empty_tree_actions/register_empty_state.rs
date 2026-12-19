use super::{
    EmptyState, EmptyStateAction, EmptyStateActionId, EmptyStateEvent, FileTree, FileTreeAction,
    FileTreeHitTestInput, FileTreeItem, FileTreeState, StorybookScreenState, TREE_FILE_ID,
    TREE_NESTED_FILE_ID, TREE_ROW_TEXT_HIT_X, TREE_SCROLL_OFFSET, TREE_VIEWPORT_HEIGHT,
    TREE_VIEWPORT_WIDTH,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_empty_state_primary_action(&mut self) {
        self.action_count += 1;
        assert!(
            matches!(
                empty_state().apply_action(EmptyStateActionId::Primary),
                Some(EmptyStateEvent::Actioned { id: EmptyStateActionId::Primary, action_id })
                    if action_id == "reload"
            ),
            "core EmptyState primary action must emit a typed Actioned event"
        );
        self.last_action = "empty_state_primary";
        self.last_event = "empty_state_actioned";
        self.last_setting = "empty_state.primary_action";
        self.last_setting_value = "reload";
        self.state_label = "action=reload";
    }

    pub(in crate::visual) fn register_empty_state_hover(&mut self) {
        self.action_count += 1;
        self.preview_hovered = true;
        self.last_action = "empty_state_hover";
        self.last_event = "hover_start";
        self.last_setting = "empty_state.hover";
        self.last_setting_value = "hover";
        self.state_label = "hover=primary";
    }

    pub(in crate::visual) fn register_empty_state_focus(&mut self) {
        self.action_count += 1;
        self.button_focused = true;
        self.last_action = "empty_state_focus";
        self.last_event = "focus";
        self.last_setting = "empty_state.focus";
        self.last_setting_value = "focus";
        self.state_label = "focus=primary";
    }

    pub(in crate::visual) fn register_empty_state_keyboard_action(&mut self) {
        if !self.button_focused {
            self.last_action = "empty_state_keyboard_without_focus";
            self.last_event = "empty_state_keyboard_ignored";
            self.state_label = "focused=false";
            return;
        }
        self.action_count += 1;
        assert!(
            matches!(
                empty_state().apply_action(EmptyStateActionId::Primary),
                Some(EmptyStateEvent::Actioned { id: EmptyStateActionId::Primary, action_id })
                    if action_id == "reload"
            ),
            "core EmptyState keyboard action must emit the primary Actioned event"
        );
        self.last_action = "empty_state_keyboard_primary";
        self.last_event = "empty_state_actioned";
        self.last_setting = "empty_state.keyboard";
        self.last_setting_value = "reload";
        self.state_label = "keyboard=reload";
    }

    pub(in crate::visual) fn register_tree_view_hover(&mut self) {
        self.action_count += 1;
        let mut file_tree_state = FileTreeState::default();
        file_tree_state.set_hovered_item(Some(TREE_FILE_ID.to_string()));
        let tree = FileTree::render_with_state_and_offset(
            &tree_items(),
            TREE_FILE_ID,
            TREE_VIEWPORT_WIDTH,
            TREE_VIEWPORT_HEIGHT,
            0,
            &file_tree_state,
        );
        let tree_view = &tree.root().children()[0];
        assert_eq!(TREE_FILE_ID, tree_view.props().tree.hovered_id);
        self.preview_hovered = true;
        self.last_action = "tree_hover_item";
        self.last_event = "hover_start";
        self.last_setting = "tree.hover";
        self.last_setting_value = TREE_FILE_ID;
        self.state_label = "hover=katana/a.md";
    }

    pub(in crate::visual) fn register_tree_view_focus(&mut self) {
        self.action_count += 1;
        let target = FileTree::hit_target_for_item_with_state(
            &tree_items(),
            &FileTreeState::default(),
            TREE_FILE_ID,
            0,
            TREE_VIEWPORT_WIDTH,
        );
        assert_eq!(
            Some(TREE_FILE_ID),
            target.as_ref().map(|target| target.item_id.as_str()),
            "the fixed Storybook tree item must have a focus target"
        );
        self.button_focused = true;
        self.tree_view_focused_id = TREE_FILE_ID;
        self.last_action = "tree_focus_item";
        self.last_event = "tree_item_focused";
        self.last_setting = "tree.focus";
        self.last_setting_value = TREE_FILE_ID;
        self.state_label = "focus=katana/a.md";
    }

    pub(in crate::visual) fn scroll_tree_view(&mut self, delta_y: f32) -> bool {
        let before = self.tree_view_scroll_offset;
        let step = crate::visual::layout_metrics::SCROLL_STEP as u32;
        self.tree_view_scroll_offset = if delta_y < 0.0 {
            self.tree_view_scroll_offset
                .saturating_add(step)
                .min(TREE_SCROLL_OFFSET)
        } else {
            self.tree_view_scroll_offset.saturating_sub(step)
        };
        if self.tree_view_scroll_offset == before {
            return false;
        }
        self.action_count += 1;
        let target = FileTree::hit_target_with_state(
            &tree_items(),
            &FileTreeState::default(),
            FileTreeHitTestInput {
                pointer_x: TREE_ROW_TEXT_HIT_X,
                pointer_y: 1,
                scroll_offset_y: self.tree_view_scroll_offset,
            },
            TREE_VIEWPORT_WIDTH,
        );
        assert!(
            target
                .as_ref()
                .is_some_and(|target| target.action != FileTreeAction::None),
            "a changed Storybook tree scroll offset must retain a visible action target"
        );
        self.last_action = "tree_scroll_retained";
        self.last_event = "tree_scroll_offset_kept";
        self.last_setting = "tree.scroll";
        self.last_setting_value = "wheel";
        self.state_label = "scroll=retained";
        true
    }
}

pub(super) fn empty_state() -> EmptyState {
    EmptyState::new("No diagnostics")
        .body("日本語 mixed text")
        .primary_action(EmptyStateAction::new("reload", "Reload"))
        .secondary_action(EmptyStateAction::new("docs", "Open docs"))
}

pub(super) fn tree_items() -> Vec<FileTreeItem> {
    vec![
        FileTreeItem::new(TREE_FILE_ID, TREE_FILE_ID),
        FileTreeItem::new(TREE_NESTED_FILE_ID, TREE_NESTED_FILE_ID).icon("markdown"),
    ]
}
