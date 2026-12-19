use super::{
    MeasuredNodeHeightCache, ScrollHitClip, TextRenderer, UiHostActionPlan, UiNode,
    UiTreeDocumentTypography, UiTreeHostActionHit, UiTreeHostActionHitCollector, UiTreeRenderArea,
    render_origin_y,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn collect_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> Vec<UiTreeHostActionHit> {
        Self::collect_with_scroll_clip(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Viewport,
        )
    }

    pub(in super::super) fn collect_document_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> Vec<UiTreeHostActionHit> {
        Self::collect_with_scroll_clip(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Document,
        )
    }

    pub(super) fn collect_with_scroll_clip<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
        scroll_clip: ScrollHitClip,
    ) -> Vec<UiTreeHostActionHit> {
        let mut collector = Self::collector(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            scroll_clip,
        );
        collector.node(root, area.x);
        collector.hits
    }

    pub(super) fn node_hit_collector<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
        scroll_clip: ScrollHitClip,
    ) -> UiTreeHostActionHitCollector<'a> {
        Self::collector_with_actions(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            scroll_clip,
            Vec::new(),
        )
    }

    pub(super) fn collector<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
        scroll_clip: ScrollHitClip,
    ) -> UiTreeHostActionHitCollector<'a> {
        let actions = if scroll_clip == ScrollHitClip::Viewport {
            Vec::new()
        } else {
            UiHostActionPlan::collect_from_root(root)
        };
        Self::collector_with_actions(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            scroll_clip,
            actions,
        )
    }

    pub(super) fn collector_with_actions<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
        scroll_clip: ScrollHitClip,
        actions: Vec<UiHostActionPlan>,
    ) -> UiTreeHostActionHitCollector<'a> {
        UiTreeHostActionHitCollector {
            area,
            viewport_left_boundary: area.x,
            actions,
            hits: Vec::new(),
            node_hits: Vec::new(),
            y: render_origin_y(root, area),
            text_logical_y: render_origin_y(root, area) as f32,
            text,
            export_text,
            code_text,
            typography,
            scroll_clip,
            viewport_bottom: None,
            semantic_node_id: None,
            height_cache: MeasuredNodeHeightCache::default(),
            #[cfg(test)]
            visited_node_count: 0,
        }
    }
}
