use super::{UiHostActionPlan, UiTreeHostActionHit, UiTreeHostActionHitCollector, clip_scroll_hit};

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn append_scroll_hits(
        &mut self,
        content_collector: Self,
        viewport_x: usize,
        viewport_y: usize,
        viewport_width: usize,
        viewport_height: usize,
        source_y: f32,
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
}
