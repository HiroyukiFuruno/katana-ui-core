use super::{
    ScrollHitClip, TextRenderer, UiNode, UiTreeDocumentTypography, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeNodeHit, UiTreeRenderArea, clip_action_hits_to_viewport,
    clip_node_hits_to_viewport,
};
#[cfg(test)]
use katana_ui_core::facade::UiCoreFacade;

impl UiTreeHostActionHitCollector<'_> {
    #[cfg(test)]
    pub(in super::super) fn collect(
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> Vec<UiTreeHostActionHit> {
        let facade = UiCoreFacade::default();
        let text = TextRenderer::load(&facade, facade.default_font_role());
        let export_text = TextRenderer::load(&facade, facade.default_font_role());
        let code_text = TextRenderer::load(&facade, "code");
        Self::collect_with_renderers(
            root,
            area,
            &text,
            &export_text,
            &code_text,
            UiTreeDocumentTypography::default(),
        )
    }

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
            ScrollHitClip::Document,
        );
        collector.node(root, 0);
        (
            clip_action_hits_to_viewport(collector.hits, area),
            clip_node_hits_to_viewport(collector.node_hits, area),
        )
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
}
