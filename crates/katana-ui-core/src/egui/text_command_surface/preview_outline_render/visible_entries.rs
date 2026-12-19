use super::{
    NavigationEntry, NavigationSubmission, OutlineRender, OutlineRowLayout, OutlineViewport,
    PreviewPanelState, TreeNode, TreeView, row_id, viewport,
};

pub(super) fn visible_entries(
    entries: &[NavigationEntry],
    path: &[String],
    state: &PreviewPanelState,
    output: &mut Vec<(Vec<String>, NavigationEntry, usize)>,
) {
    for entry in entries {
        let mut key = path.to_vec();
        key.push(entry.key.clone());
        output.push((key.clone(), entry.clone(), path.len().saturating_sub(1)));
        if state.expanded.contains(&key) {
            visible_entries(&entry.children, &key, state, output);
        }
    }
}

impl OutlineRender<'_> {
    pub(in super::super) fn show(
        &mut self,
        entries: &[NavigationEntry],
        state: &mut PreviewPanelState,
        bounds: egui::Rect,
    ) -> Result<Vec<NavigationSubmission>, String> {
        let mut rows = Vec::new();
        visible_entries(entries, &[self.namespace.to_owned()], state, &mut rows);
        if rows.is_empty() {
            self.painter
                .label(self.ui, self.plan, bounds, "項目なし", self.style)?;
            return Ok(Vec::new());
        }
        let tree = rows
            .iter()
            .fold(TreeView::new(""), |tree, (path, entry, depth)| {
                let node = TreeNode::new(format!("{path:?}"), &entry.label, *depth);
                tree.item(if entry.children.is_empty() {
                    node
                } else {
                    node.directory().expanded(state.expanded.contains(path))
                })
            });
        let viewport = viewport(
            self.ui,
            self.generation,
            self.namespace,
            state,
            &rows,
            bounds,
        );
        self.render_rows(&tree, &rows, state, viewport)
    }

    pub(super) fn render_rows(
        &mut self,
        tree: &TreeView,
        rows: &[(Vec<String>, NavigationEntry, usize)],
        state: &mut PreviewPanelState,
        viewport: OutlineViewport,
    ) -> Result<Vec<NavigationSubmission>, String> {
        let mut submissions = Vec::new();
        for (index, (path, entry, depth)) in rows.iter().enumerate() {
            let row_rect = egui::Rect::from_min_size(
                egui::pos2(
                    viewport.bounds.left(),
                    viewport.bounds.top() + index as f32 * TreeView::row_height() as f32
                        - viewport.scroll_offset,
                ),
                egui::vec2(viewport.bounds.width(), TreeView::row_height() as f32),
            );
            let rect = row_rect.intersect(viewport.bounds);
            if rect.height() <= 0.0 {
                continue;
            }
            let (response, selected, enabled) = self.row_response(path, entry, state, rect);
            if response.clicked() {
                response.request_focus();
            }
            if enabled
                && response.enabled()
                && self.row_activation_requested(&response)
                && let Some(submission) = self.activate_row_at(
                    tree,
                    path,
                    entry,
                    state,
                    viewport,
                    response.interact_pointer_pos().unwrap_or(rect.center()),
                )
            {
                submissions.push(submission);
            }
            self.paint_row(
                entry,
                path,
                *depth,
                selected,
                state,
                OutlineRowLayout {
                    bounds: row_rect,
                    clip_bounds: rect,
                },
            )?;
        }
        Ok(submissions)
    }

    pub(super) fn row_response(
        &mut self,
        path: &[String],
        entry: &NavigationEntry,
        state: &PreviewPanelState,
        rect: egui::Rect,
    ) -> (egui::Response, bool, bool) {
        let enabled = entry.target.is_some() || !entry.children.is_empty();
        let id = row_id(self.ui, self.generation, path);
        let response = self.ui.interact(
            rect,
            id,
            if enabled {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, enabled, &entry.accessibility_label)
        });
        let selected = entry
            .target
            .as_ref()
            .is_some_and(|target| Some(target) == self.current.or(state.selected.as_ref()));
        self.ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::TreeItem);
            node.set_selected(selected);
            if !entry.children.is_empty() {
                node.set_expanded(state.expanded.contains(path));
            }
        });
        (response, selected, enabled)
    }

    pub(super) fn row_activation_requested(&self, response: &egui::Response) -> bool {
        let keyboard = response.has_focus()
            && self.ui.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
            });
        let accessible = self.ui.input(|input| {
            input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
        });
        response.clicked() || keyboard || accessible
    }
}
