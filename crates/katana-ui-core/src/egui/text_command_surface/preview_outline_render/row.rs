use super::{
    INDENT, NavigationEntry, NavigationSubmission, OutlineRender, OutlineRowLayout,
    OutlineViewport, PreviewPanelState, TreeView, TreeViewAction, TreeViewHitTestInput,
};

impl OutlineRender<'_> {
    pub(super) fn activate_row_at(
        &self,
        tree: &TreeView,
        path: &[String],
        entry: &NavigationEntry,
        state: &mut PreviewPanelState,
        viewport: OutlineViewport,
        pointer: egui::Pos2,
    ) -> Option<NavigationSubmission> {
        let hit = tree.hit_test(TreeViewHitTestInput {
            pointer_x: (pointer.x - viewport.bounds.left()).max(0.0) as u32,
            pointer_y: (pointer.y - viewport.bounds.top()).max(0.0) as u32,
            scroll_offset_y: viewport.scroll_offset.max(0.0) as u32,
        });
        match hit {
            TreeViewAction::ToggleNode { .. } => {
                if !state.expanded.remove(path) {
                    state.expanded.insert(path.to_vec());
                }
            }
            TreeViewAction::SelectNode { .. } => {
                if let Some(target) = &entry.target {
                    state.selected = Some(target.clone());
                    return Some(self.port.submit(target.clone()));
                }
            }
            _ => {}
        }
        None
    }

    pub(super) fn paint_row(
        &mut self,
        entry: &NavigationEntry,
        path: &[String],
        depth: usize,
        selected: bool,
        state: &PreviewPanelState,
        layout: OutlineRowLayout,
    ) -> Result<(), String> {
        let label = format!(
            "{}{}{}",
            if selected { "• " } else { "" },
            if entry.children.is_empty() {
                ""
            } else if state.expanded.contains(path) {
                "− "
            } else {
                "+ "
            },
            entry.label
        );
        let text_bounds = egui::Rect::from_min_max(
            layout.bounds.min + egui::vec2(depth as f32 * INDENT, 0.0),
            layout.bounds.max,
        );
        self.painter.label_clipped(
            self.ui,
            self.plan,
            text_bounds,
            layout.clip_bounds,
            &label,
            self.style,
        )?;
        Ok(())
    }
}
