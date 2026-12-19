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

#[path = "ui_tree_canvas_hit/collect_renderers_viewport.rs"]
mod collect_renderers_viewport;

#[path = "ui_tree_canvas_hit/collect_collector_renderers.rs"]
mod collect_collector_renderers;
