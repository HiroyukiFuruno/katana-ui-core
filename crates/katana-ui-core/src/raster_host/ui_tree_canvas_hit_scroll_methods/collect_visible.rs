use super::{
    ScrollContainerPadding, ThemeSnapshot, UiNode, UiTreeCanvasPalette,
    UiTreeHostActionHitCollector, UiTreeTextContext, auto_hover_text_child,
    can_render_children_incrementally, child_container_x, dimension_px, scroll_child_render_area,
    scroll_container_gap,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn collect_visible_children(&mut self, node: &UiNode, x: usize, source_y: f32) {
        for child in node.children() {
            if self.y as f32
                >= self
                    .viewport_bottom
                    .unwrap_or(source_y + self.area.height as f32)
            {
                break;
            }
            self.collect_visible_node(child, x, source_y);
        }
    }

    pub(in crate::raster_host) fn collect_visible_node(
        &mut self,
        node: &UiNode,
        x: usize,
        source_y: f32,
    ) {
        #[cfg(test)]
        {
            self.visited_node_count += 1;
        }
        if can_render_children_incrementally(node) {
            self.collect_visible_incremental_container(node, x, source_y);
            return;
        }
        let node_top = self.y;
        let node_logical_top = self.text_logical_y.max(node_top as f32);
        let text_context = UiTreeTextContext {
            text: self.text,
            export_text: self.export_text,
            code_text: self.code_text,
            palette: UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark()),
            typography: self.typography,
        };
        let node_height = self
            .height_cache
            .height(node, text_context, x, self.area)
            .max(1);
        let node_logical_height = if node.kind() == katana_ui_core::render_model::UiNodeKind::Text {
            self.logical_text_hit_height(node, x)
        } else if let Some(text_child) = auto_hover_text_child(node) {
            self.logical_text_hit_height(text_child, x)
        } else {
            node_height as f32
        };
        let node_logical_bottom = node_logical_top + node_logical_height;
        let node_bottom = node_logical_bottom.floor().max(0.0) as usize;
        self.y = node_bottom;
        self.text_logical_y = node_logical_bottom;
        if node_logical_bottom <= source_y || node_logical_top >= source_y + self.area.height as f32
        {
            return;
        }
        self.y = node_top;
        self.text_logical_y = node_logical_top;
        self.node(node, x);
    }

    pub(super) fn collect_visible_incremental_container(
        &mut self,
        node: &UiNode,
        x: usize,
        source_y: f32,
    ) {
        let container_logical_top = self.text_logical_y;
        let requested_height = dimension_px(&node.props().common.height);
        let requested_logical_bottom = container_logical_top + requested_height as f32;
        let padding = ScrollContainerPadding::from_node(node);
        self.advance_y(padding.top);
        let child_x = child_container_x(node, x).saturating_add(padding.left);
        let previous_area = self.area;
        self.area = scroll_child_render_area(self.area, node, child_x, padding);
        let gap = scroll_container_gap(node);
        for (index, child) in node.children().iter().enumerate() {
            if index > 0 {
                self.advance_y(gap);
            }
            let visible_bottom = self
                .viewport_bottom
                .unwrap_or(source_y + previous_area.height as f32);
            if self.y as f32 >= visible_bottom {
                break;
            }
            if requested_height > 0 && self.text_logical_y >= requested_logical_bottom {
                break;
            }
            self.collect_visible_node(child, child_x, source_y);
        }
        self.area = previous_area;
        if requested_height > 0 {
            self.text_logical_y = requested_logical_bottom;
            self.y = requested_logical_bottom.floor().max(0.0) as usize;
        } else {
            self.advance_y(padding.bottom);
        }
    }
}
