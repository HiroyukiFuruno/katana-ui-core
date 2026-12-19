#[cfg(test)]
use super::test_support;
use super::{
    ScrollHitClip, TextRenderer, UiNode, UiTreeDocumentTypography, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeNodeHit, UiTreeRenderArea, clip_action_hits_to_viewport,
    clip_node_hits_to_viewport,
};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn collect_viewport_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> Vec<UiTreeHostActionHit> {
        let mut collector = Self::collector(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Document,
        );
        collector.node(root, 0);
        clip_action_hits_to_viewport(collector.hits, area)
    }

    pub(in super::super) fn collect_viewport_interaction_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> (Vec<UiTreeHostActionHit>, Vec<UiTreeNodeHit>) {
        let mut collector = Self::collector(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Viewport,
        );
        collector.node(root, area.x);
        #[cfg(test)]
        test_support::record_viewport_interaction_visit_count(collector.visited_node_count);
        (collector.hits, collector.node_hits)
    }

    pub(in super::super) fn collect_node_hits_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> Vec<UiTreeNodeHit> {
        let mut collector = Self::node_hit_collector(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Document,
        );
        collector.node(root, area.x);
        collector.node_hits
    }

    pub(in super::super) fn collect_viewport_node_hits_with_renderers<'a>(
        root: &UiNode,
        area: UiTreeRenderArea,
        text: &'a TextRenderer,
        export_text: &'a TextRenderer,
        code_text: &'a TextRenderer,
        typography: UiTreeDocumentTypography,
    ) -> Vec<UiTreeNodeHit> {
        let mut collector = Self::node_hit_collector(
            root,
            area,
            text,
            export_text,
            code_text,
            typography,
            ScrollHitClip::Document,
        );
        collector.node(root, 0);
        clip_node_hits_to_viewport(collector.node_hits, area)
    }
}
