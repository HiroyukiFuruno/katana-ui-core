use super::{
    MeasuredNodeHeightCache, ScrollContainerPadding, ScrollHitClip, ThemeSnapshot,
    UiHostActionPlan, UiNode, UiTreeCanvasPalette, UiTreeHostActionHit,
    UiTreeHostActionHitCollector, UiTreeRenderArea, UiTreeTextContext,
    can_render_children_incrementally, child_container_x, clip_scroll_hit, remaining_width,
    scroll_child_render_area, scroll_container_gap, scroll_source_y,
};

use crate::raster_host::ui_tree_canvas_hit_metrics::dimension_px;

use crate::raster_host::ui_tree_canvas_scroll::auto_hover_text_child;

#[path = "ui_tree_canvas_hit_scroll_collect.rs"]
mod collect;

#[path = "ui_tree_canvas_hit_scroll_methods/collect_visible.rs"]
mod collect_visible;

#[path = "ui_tree_canvas_hit_scroll_methods/scroll_area_collect.rs"]
mod scroll_area_collect;
