use super::navigation_paint::NavigationPainter;
use super::navigation_projection::{
    NavigationEntry, NavigationPort, NavigationSubmission, NavigationTarget,
};
use super::preview_controls_state::PreviewPanelState;
use super::preview_outline_scroll::{OutlineViewport, row_id, viewport};
use super::types::TextCommandSurfaceStyle;
use crate::egui::text_surface::TextSurfacePaintPlan;
use crate::molecule::{TreeNode, TreeView, TreeViewAction, TreeViewHitTestInput};

const INDENT: f32 = 12.0;
struct OutlineRowLayout {
    bounds: egui::Rect,
    clip_bounds: egui::Rect,
}

pub(super) struct OutlineRender<'a> {
    pub(super) ui: &'a mut egui::Ui,
    pub(super) painter: &'a mut NavigationPainter,
    pub(super) plan: &'a mut TextSurfacePaintPlan,
    pub(super) style: &'a TextCommandSurfaceStyle,
    pub(super) port: &'a NavigationPort,
    pub(super) generation: u64,
    pub(super) namespace: &'a str,
    pub(super) current: Option<&'a NavigationTarget>,
}

fn visible_entries(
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
    pub(super) fn show(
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

    fn render_rows(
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

    fn row_response(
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

    fn row_activation_requested(&self, response: &egui::Response) -> bool {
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

    fn activate_row_at(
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

    fn paint_row(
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

#[cfg(test)]
#[path = "preview_outline_render_tests.rs"]
mod tests;
