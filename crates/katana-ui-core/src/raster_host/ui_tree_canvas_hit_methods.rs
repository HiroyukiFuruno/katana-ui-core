use super::{
    ContainerPadding, INDENT, MeasuredNodeHeightCache, NODE_GAP, ScrollContainerPadding,
    ScrollHitClip, SettingsListLayoutMetrics, TEXT_HEIGHT, TextRenderer, ThemeSnapshot,
    UI_LINK_OPEN_ACTION_ID, UiHostActionPlan, UiNode, UiNodeKind, UiTextSpan, UiTreeCanvasPalette,
    UiTreeHitRect, UiTreeHostActionHit, UiTreeHostActionHitCollector, UiTreeNodeHit,
    UiTreeRenderArea, UiTreeRowLayout, UiTreeTextContext, UiTreeTextMetrics, UiTreeTextRenderer,
    UiTreeTextRoleRenderer, absolute_child_rect, button_dimensions,
    can_render_children_incrementally, checkbox_row_height, checkbox_row_width, child_container_x,
    child_render_area, clip_scroll_hit, dimension_px, duplicate_panel_label, frame_height,
    has_absolute_child, image_target_size, is_absolute, logical_image_height_exact,
    logical_image_width_exact, measured_node_height, node_cursor, remaining_width,
    scroll_child_render_area, scroll_container_gap, scroll_source_y, semantic_node_id,
    should_draw_container_label, toggle_dimensions, tree_parts,
};

#[path = "ui_tree_canvas_hit_action_methods.rs"]
mod ui_tree_canvas_hit_action_methods;

#[path = "ui_tree_canvas_hit_container_methods.rs"]
mod ui_tree_canvas_hit_container_methods;

#[path = "ui_tree_canvas_hit_control_methods.rs"]
mod ui_tree_canvas_hit_control_methods;

#[path = "ui_tree_canvas_hit_scroll_methods.rs"]
mod ui_tree_canvas_hit_scroll_methods;

#[path = "ui_tree_canvas_hit_settings_methods.rs"]
mod ui_tree_canvas_hit_settings_methods;

#[path = "ui_tree_canvas_hit_text_link_methods.rs"]
mod ui_tree_canvas_hit_text_link_methods;

#[path = "ui_tree_canvas_hit_text_methods.rs"]
mod ui_tree_canvas_hit_text_methods;

#[cfg(test)]
#[path = "ui_tree_canvas_hit_methods/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_hit_methods/rect_clip_row.rs"]
mod rect_clip_row;
use rect_clip_row::{clip_node_hits_to_row, clip_row_rect, logical_rect_height};

#[path = "ui_tree_canvas_hit_methods/row_child_clip.rs"]
mod row_child_clip;
