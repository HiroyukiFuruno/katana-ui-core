use super::navigation_paint::NavigationPainter;

use super::navigation_projection::{
    NavigationEntry, NavigationPort, NavigationSubmission, NavigationTarget,
};

use super::preview_controls_state::PreviewPanelState;

use super::preview_outline_scroll::{OutlineViewport, row_id, viewport};

use super::types::TextCommandSurfaceStyle;

use crate::egui::text_surface::TextSurfacePaintPlan;

use crate::molecule::{TreeNode, TreeView, TreeViewAction, TreeViewHitTestInput};

const INDENT: f32 = 12.0;

struct OutlineRowLayout {
    bounds: egui::Rect,
    clip_bounds: egui::Rect,
}

pub(super) struct OutlineRender<'a> {
    pub(super) ui: &'a mut egui::Ui,
    pub(super) painter: &'a mut NavigationPainter,
    pub(super) plan: &'a mut TextSurfacePaintPlan,
    pub(super) style: &'a TextCommandSurfaceStyle,
    pub(super) port: &'a NavigationPort,
    pub(super) generation: u64,
    pub(super) namespace: &'a str,
    pub(super) current: Option<&'a NavigationTarget>,
}

#[cfg(test)]
#[path = "preview_outline_render_tests.rs"]
mod tests;

#[path = "preview_outline_render/row.rs"]
mod row;

#[path = "preview_outline_render/visible_entries.rs"]
mod visible_entries;
