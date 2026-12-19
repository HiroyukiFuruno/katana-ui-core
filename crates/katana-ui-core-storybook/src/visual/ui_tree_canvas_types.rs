use katana_ui_core::render_model::{UiCursor, UiHostActionPlan, UiNodeId};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiTreeRenderArea {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub scroll_y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgbaBlitRequest<'a> {
    pub rgba: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub source: RgbaSourceRect,
    pub area: UiTreeRenderArea,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgbaSourceRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasBlitRequest {
    pub dest_x: usize,
    pub dest_y: usize,
    pub width: usize,
    pub height: usize,
    pub source_y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PhysicalCanvasBlitRequest {
    pub dest_x: usize,
    pub dest_y: usize,
    /// The destination expressed in the target canvas's logical coordinate system.
    ///
    /// A physical offset cannot be divided by the scale factor when the canvas has
    /// a non-zero phase: adjacent logical edges can round to different physical
    /// spans. Keep the logical origin for selection metadata rebasing.
    pub dest_logical_x: usize,
    pub dest_logical_y: usize,
    pub width: usize,
    pub height: usize,
    pub source_y: usize,
    pub source_logical_y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiTreeHitRect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiTreeHostActionHit {
    pub action: UiHostActionPlan,
    pub rect: UiTreeHitRect,
    pub cursor: UiCursor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiTreeNodeHit {
    pub node_id: UiNodeId,
    pub semantic_node_id: Option<UiNodeId>,
    pub rect: UiTreeHitRect,
    pub cursor: UiCursor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiTreeInteractionTarget {
    pub node_id: UiNodeId,
    pub semantic_node_id: Option<UiNodeId>,
    pub action: Option<UiHostActionPlan>,
    pub rect: UiTreeHitRect,
    pub cursor: UiCursor,
}

#[derive(Debug, Clone, Copy)]
pub struct UiTreeHostActionHitQuery<'a> {
    hits: &'a [UiTreeHostActionHit],
}

#[cfg(test)]
#[path = "ui_tree_canvas_types/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_types/hit_tree_ui.rs"]
mod hit_tree_ui;
