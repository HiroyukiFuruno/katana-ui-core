use super::{
    ScrollHitClip, TextRenderer, UiNode, UiTreeDocumentTypography, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeRenderArea,
};
use katana_ui_core::facade::UiCoreFacade;
use std::cell::Cell;

thread_local! {
    static VIEWPORT_INTERACTION_VISIT_COUNT: Cell<usize> = const { Cell::new(0) };
}

impl UiTreeHostActionHitCollector<'_> {
    pub(in crate::raster_host) fn collect(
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

    pub(in crate::raster_host) fn collect_with_visit_count(
        root: &UiNode,
        area: UiTreeRenderArea,
    ) -> (Vec<UiTreeHostActionHit>, usize) {
        let facade = UiCoreFacade::default();
        let text = TextRenderer::load(&facade, facade.default_font_role());
        let export_text = TextRenderer::load(&facade, facade.default_font_role());
        let code_text = TextRenderer::load(&facade, "code");
        let mut collector = Self::collector(
            root,
            area,
            &text,
            &export_text,
            &code_text,
            UiTreeDocumentTypography::default(),
            ScrollHitClip::Viewport,
        );
        collector.node(root, 0);
        (collector.hits, collector.visited_node_count)
    }

    pub(in crate::raster_host) fn viewport_interaction_visit_count() -> usize {
        VIEWPORT_INTERACTION_VISIT_COUNT.with(Cell::get)
    }
}

pub(super) fn record_viewport_interaction_visit_count(count: usize) {
    VIEWPORT_INTERACTION_VISIT_COUNT.with(|current| current.set(count));
}
