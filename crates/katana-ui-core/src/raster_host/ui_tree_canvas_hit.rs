use super::text::TextRenderer;
use super::ui_tree_canvas_checkbox::{checkbox_row_height, checkbox_row_width};
use super::ui_tree_canvas_hit_metrics::{
    INDENT, NODE_GAP, TEXT_HEIGHT, absolute_child_rect, button_dimensions, child_container_x,
    dimension_px, frame_height, has_absolute_child, is_absolute, remaining_width, render_origin_y,
    should_draw_container_label, toggle_dimensions,
};
use super::ui_tree_canvas_image_metrics::{
    image_target_size, logical_image_height_exact, logical_image_width_exact,
};
use super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::ui_tree_canvas_row_layout::UiTreeRowLayout;
use super::ui_tree_canvas_scroll_height_cache::MeasuredNodeHeightCache;
use super::ui_tree_canvas_scroll_measure::{
    ContainerPadding as ScrollContainerPadding, can_render_children_incrementally,
    child_render_area as scroll_child_render_area, container_gap as scroll_container_gap,
    measured_node_height,
};
use super::ui_tree_canvas_text::{UiTreeTextContext, UiTreeTextRenderer};
use super::ui_tree_canvas_text_metrics::{UiTreeDocumentTypography, UiTreeTextMetrics};
use super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;
use super::ui_tree_canvas_tree_parts as tree_parts;
use super::ui_tree_canvas_types::{
    UiTreeHitRect, UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea,
};
#[path = "ui_tree_canvas_hit_geometry.rs"]
mod geometry;
use geometry::{
    ContainerPadding, ScrollHitClip, child_render_area, clip_scroll_hit, duplicate_panel_label,
    node_cursor, scroll_source_y,
};
use katana_ui_core::molecule::SettingsListLayoutMetrics;
use katana_ui_core::render_model::{
    UI_LINK_OPEN_ACTION_ID, UiCursor, UiHostActionPlan, UiNode, UiNodeId, UiNodeKind, UiTextSpan,
};
use katana_ui_core::theme::ThemeSnapshot;
#[path = "ui_tree_canvas_hit_methods.rs"]
mod methods;
#[cfg(test)]
#[path = "ui_tree_canvas_hit_test_support.rs"]
mod test_support;
#[path = "ui_tree_canvas_hit_viewport.rs"]
mod viewport;
use viewport::{clip_action_hits_to_viewport, clip_node_hits_to_viewport, semantic_node_id};

pub(super) struct UiTreeHostActionHitCollector<'a> {
    area: UiTreeRenderArea,
    viewport_left_boundary: usize,
    actions: Vec<UiHostActionPlan>,
    hits: Vec<UiTreeHostActionHit>,
    node_hits: Vec<UiTreeNodeHit>,
    y: usize,
    text_logical_y: f32,
    text: &'a TextRenderer,
    export_text: &'a TextRenderer,
    code_text: &'a TextRenderer,
    typography: UiTreeDocumentTypography,
    scroll_clip: ScrollHitClip,
    viewport_bottom: Option<f32>,
    semantic_node_id: Option<UiNodeId>,
    height_cache: MeasuredNodeHeightCache,
    #[cfg(test)]
    visited_node_count: usize,
}

impl UiTreeHostActionHitCollector<'_> {
    pub(super) fn collect_with_renderers<'a>(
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

    pub(super) fn collect_viewport_with_renderers<'a>(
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

    pub(super) fn collect_viewport_interaction_with_renderers<'a>(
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

    pub(super) fn collect_node_hits_with_renderers<'a>(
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

    pub(super) fn collect_viewport_node_hits_with_renderers<'a>(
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

    pub(super) fn collect_document_with_renderers<'a>(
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

    fn collect_with_scroll_clip<'a>(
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

    fn node_hit_collector<'a>(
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

    fn collector<'a>(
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

    fn collector_with_actions<'a>(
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
