use super::{
    MeasuredNodeHeightCache, ScrollHitClip, UiNode, UiTreeHostActionHitCollector, UiTreeRenderArea,
    remaining_width, scroll_source_y,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn scroll_area(&mut self, node: &UiNode, x: usize) {
        let viewport_top = self.y;
        let viewport_logical_top = self.text_logical_y.max(viewport_top as f32);
        let viewport_width = (node.props().scroll_area.viewport_width as usize)
            .min(remaining_width(self.area, x))
            .max(1);
        let viewport_height = (node.props().scroll_area.viewport_height as usize)
            .min(
                self.area
                    .height
                    .saturating_sub(viewport_top.saturating_sub(self.area.y)),
            )
            .max(1);
        let previous_area = self.area;
        let source_y = scroll_source_y(node, previous_area);
        match self.scroll_clip {
            ScrollHitClip::Viewport => self.collect_scroll_area_hits(
                node,
                x,
                viewport_top,
                viewport_width,
                viewport_height,
                source_y,
            ),
            ScrollHitClip::Document => {
                self.collect_scroll_area_document_hits(node, x, viewport_top, viewport_width)
            }
        }
        self.text_logical_y = viewport_logical_top + viewport_height as f32;
        self.y = self.text_logical_y.floor().max(0.0) as usize;
    }

    pub(in super::super) fn collect_scroll_area_hits(
        &mut self,
        node: &UiNode,
        viewport_x: usize,
        viewport_y: usize,
        viewport_width: usize,
        viewport_height: usize,
        source_y: f32,
    ) {
        let content_height = node
            .props()
            .scroll_area
            .content_height
            .max(node.props().scroll_area.viewport_height)
            .max(viewport_height as u32) as usize;
        let content_area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: viewport_width,
            height: content_height,
            scroll_y: 0.0,
        };
        let mut content_collector =
            self.scroll_content_collector(content_area, viewport_height, source_y);
        content_collector.collect_visible_children(node, 0, source_y);
        #[cfg(test)]
        {
            self.visited_node_count += content_collector.visited_node_count;
        }
        self.append_scroll_hits(
            content_collector,
            viewport_x,
            viewport_y,
            viewport_width,
            viewport_height,
            source_y,
        );
    }

    pub(super) fn scroll_content_collector(
        &self,
        content_area: UiTreeRenderArea,
        viewport_height: usize,
        source_y: f32,
    ) -> Self {
        UiTreeHostActionHitCollector {
            area: content_area,
            viewport_left_boundary: content_area.x,
            actions: self.actions.clone(),
            hits: Vec::new(),
            node_hits: Vec::new(),
            y: 0,
            text_logical_y: 0.0,
            text: self.text,
            export_text: self.export_text,
            code_text: self.code_text,
            typography: self.typography,
            scroll_clip: self.scroll_clip,
            viewport_bottom: Some(source_y + viewport_height as f32),
            semantic_node_id: self.semantic_node_id.clone(),
            height_cache: MeasuredNodeHeightCache::default(),
            #[cfg(test)]
            visited_node_count: 0,
        }
    }

    pub(in super::super) fn collect_scroll_area_document_hits(
        &mut self,
        node: &UiNode,
        viewport_x: usize,
        viewport_y: usize,
        viewport_width: usize,
    ) {
        let content_height = node
            .props()
            .scroll_area
            .content_height
            .max(node.props().scroll_area.viewport_height)
            .max(1) as usize;
        let content_area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: viewport_width,
            height: content_height,
            scroll_y: 0.0,
        };
        let mut content_collector = UiTreeHostActionHitCollector {
            area: content_area,
            viewport_left_boundary: content_area.x,
            actions: self.actions.clone(),
            hits: Vec::new(),
            node_hits: Vec::new(),
            y: 0,
            text_logical_y: 0.0,
            text: self.text,
            export_text: self.export_text,
            code_text: self.code_text,
            typography: self.typography,
            scroll_clip: self.scroll_clip,
            viewport_bottom: None,
            semantic_node_id: self.semantic_node_id.clone(),
            height_cache: MeasuredNodeHeightCache::default(),
            #[cfg(test)]
            visited_node_count: 0,
        };
        for child in node.children() {
            content_collector.node(child, 0);
        }
        self.hits
            .extend(content_collector.hits.into_iter().map(|mut hit| {
                hit.rect.x = viewport_x.saturating_add(hit.rect.x);
                hit.rect.y = viewport_y.saturating_add(hit.rect.y);
                hit
            }));
        self.node_hits
            .extend(content_collector.node_hits.into_iter().map(|mut hit| {
                hit.rect.x = viewport_x.saturating_add(hit.rect.x);
                hit.rect.y = viewport_y.saturating_add(hit.rect.y);
                hit
            }));
    }
}
