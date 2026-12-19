use super::{
    UiNode, UiNodeKind, UiTreeHitRect, UiTreeHostActionHit, UiTreeHostActionHitCollector,
    UiTreeRowLayout, clip_node_hits_to_row, clip_row_rect, dimension_px, logical_rect_height,
    measured_node_height, remaining_width, semantic_node_id,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn node(&mut self, node: &UiNode, x: usize) {
        let logical_start_y = self.text_logical_y.max(self.y as f32);
        self.text_logical_y = logical_start_y;
        let previous_semantic_node_id = self.semantic_node_id.clone();
        if let Some(semantic_node_id) = semantic_node_id(node) {
            self.semantic_node_id = Some(semantic_node_id);
        }
        let start_y = self.y;
        match node.kind() {
            UiNodeKind::Row => self.row(node, x),
            UiNodeKind::Accordion => self.accordion(node, x),
            UiNodeKind::ImageSurface => self.image(node, x),
            UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => {
                self.button(node, x)
            }
            UiNodeKind::Toggle => self.toggle(node, x),
            UiNodeKind::Input
            | UiNodeKind::TextArea
            | UiNodeKind::SearchBox
            | UiNodeKind::SelectBox
            | UiNodeKind::ComboBox => self.text_entry_control(node, x),
            UiNodeKind::SettingsList => self.settings_list(node, x),
            UiNodeKind::Panel => self.settings_panel(node, x),
            UiNodeKind::FormField => self.settings_form_field(node, x),
            UiNodeKind::TreeView => self.tree_view(node, x),
            UiNodeKind::ScrollArea => self.scroll_area(node, x),
            UiNodeKind::Checkbox => self.checkbox(node, x),
            UiNodeKind::ProgressBar => self.progress(node, x),
            UiNodeKind::Divider
            | UiNodeKind::Spinner
            | UiNodeKind::LoadingDots
            | UiNodeKind::Text => self.text(node, x),
            _ => self.container(node, x),
        }
        let requested_height = dimension_px(&node.props().common.height);
        if node.kind() != UiNodeKind::Text && requested_height > 0 {
            self.text_logical_y = logical_start_y + requested_height as f32;
            self.y = self.text_logical_y.floor().max(0.0) as usize;
        } else if node.kind() == UiNodeKind::Accordion {
            self.y = self.text_logical_y.floor().max(0.0) as usize;
        } else if node.kind() != UiNodeKind::Text {
            let advance = self.y.saturating_sub(start_y);
            self.text_logical_y = self.text_logical_y.max(logical_start_y + advance as f32);
            self.y = self.text_logical_y.floor().max(0.0) as usize;
        }
        self.semantic_node_id = previous_semantic_node_id;
    }

    pub(in super::super) fn row(&mut self, node: &UiNode, x: usize) {
        let row_x = UiTreeRowLayout::row_x(node, x);
        let row_top = self.y;
        let row_logical_top = self.text_logical_y;
        let requested_height = dimension_px(&node.props().common.height);
        let mut row_bottom = self.y;
        let mut row_logical_bottom = self.text_logical_y;
        for child_layout in UiTreeRowLayout::children(node, x, self.area) {
            self.text_logical_y = self.row_child_logical_y(
                node,
                child_layout.child,
                row_logical_top,
                child_layout.x,
                requested_height,
            );
            self.y = self.text_logical_y.floor().max(0.0) as usize;
            let child_action_start = self.hits.len();
            let child_node_start = self.node_hits.len();
            self.node(child_layout.child, child_layout.x);
            if self.centers_fixed_row(node, requested_height) {
                self.clip_row_child_hits(
                    child_action_start,
                    child_node_start,
                    row_logical_top,
                    requested_height,
                );
            }
            row_bottom = row_bottom.max(self.y);
            row_logical_bottom = row_logical_bottom.max(self.text_logical_y);
        }
        let row_height = if self.centers_fixed_row(node, requested_height) {
            logical_rect_height(row_logical_top, requested_height)
        } else {
            row_bottom.saturating_sub(row_top)
        };
        if row_height > 0 {
            self.push_node_action_hits(
                node,
                UiTreeHitRect {
                    x: row_x,
                    y: row_top,
                    width: remaining_width(self.area, row_x),
                    height: row_height,
                },
            );
        }
        self.y = row_bottom;
        self.text_logical_y = row_logical_bottom;
    }

    pub(super) fn row_child_logical_y(
        &mut self,
        row: &UiNode,
        child: &UiNode,
        row_top: f32,
        child_x: usize,
        requested_height: usize,
    ) -> f32 {
        if !self.centers_fixed_row(row, requested_height) {
            return row_top;
        }
        let child_height = if child.kind() == UiNodeKind::Text {
            self.logical_text_hit_height(child, child_x)
        } else {
            measured_node_height(child, self.text_context(), child_x, self.area) as f32
        };
        row_top + (requested_height as f32 - child_height).max(0.0) / 2.0
    }

    pub(super) fn centers_fixed_row(&self, row: &UiNode, requested_height: usize) -> bool {
        requested_height > 0
            && self
                .typography
                .document_typography
                .has_fractional_baseline()
            && row.props().common.align_items == katana_ui_core::render_model::UiAlignItems::Center
    }

    pub(super) fn clip_row_child_hits(
        &mut self,
        action_start: usize,
        node_start: usize,
        row_logical_top: f32,
        row_height: usize,
    ) {
        let row_top = row_logical_top.floor().max(0.0) as usize;
        let row_bottom = row_top.saturating_add(logical_rect_height(row_logical_top, row_height));
        clip_action_hits_to_row(&mut self.hits, action_start, row_top, row_bottom);
        clip_node_hits_to_row(&mut self.node_hits, node_start, row_top, row_bottom);
    }
}

pub(super) fn clip_action_hits_to_row(
    hits: &mut Vec<UiTreeHostActionHit>,
    start: usize,
    row_top: usize,
    row_bottom: usize,
) {
    let clipped = hits
        .drain(start..)
        .filter_map(|mut hit| {
            hit.rect = clip_row_rect(hit.rect, row_top, row_bottom)?;
            Some(hit)
        })
        .collect::<Vec<_>>();
    hits.extend(clipped);
}
