use super::{
    ThemeSnapshot, UiHostActionPlan, UiNode, UiTreeCanvasPalette, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeTextContext, can_render_children_incrementally,
    clip_scroll_hit,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn append_clipped_scroll_hits(
        &mut self,
        content_collector: UiTreeHostActionHitCollector<'_>,
        viewport_x: usize,
        viewport_y: usize,
        viewport_width: usize,
        viewport_height: usize,
        source_y: usize,
    ) {
        self.hits
            .extend(content_collector.hits.into_iter().filter_map(|hit| {
                clip_scroll_hit(
                    hit,
                    viewport_x,
                    viewport_y,
                    viewport_width,
                    viewport_height,
                    source_y,
                )
            }));
        self.node_hits.extend(
            content_collector
                .node_hits
                .into_iter()
                .filter_map(|mut hit| {
                    let action_hit = UiTreeHostActionHit {
                        action: UiHostActionPlan::new(
                            hit.node_id.clone(),
                            katana_ui_core::render_model::UiHostActionSpec::command(
                                "node-hit", "Node hit",
                            ),
                        ),
                        rect: hit.rect,
                        cursor: hit.cursor,
                    };
                    clip_scroll_hit(
                        action_hit,
                        viewport_x,
                        viewport_y,
                        viewport_width,
                        viewport_height,
                        source_y,
                    )
                    .map(|clipped| {
                        hit.rect = clipped.rect;
                        hit
                    })
                }),
        );
    }

    pub(in crate::visual) fn collect_visible_node(
        &mut self,
        node: &UiNode,
        x: usize,
        source_y: usize,
    ) {
        if can_render_children_incrementally(node) {
            self.collect_visible_incremental_container(node, x, source_y);
            return;
        }
        let node_top = self.y;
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
        let node_bottom = node_top.saturating_add(node_height);
        self.y = node_bottom;
        if node_bottom <= source_y || node_top >= source_y.saturating_add(self.area.height) {
            return;
        }
        let previous_y = self.y;
        self.y = node_top;
        self.node(node, x);
        self.y = previous_y;
    }
}
