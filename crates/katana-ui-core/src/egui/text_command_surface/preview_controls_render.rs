use super::navigation_paint::{NavigationPainter, ui_rect};

use super::navigation_projection::NavigationSubmission;

use super::preview_controls_projection::PreviewControlsProjectionLease;

use super::preview_controls_state::{PANEL_STRIP_HEIGHT, PreviewPanelState, panel_bounds};

use super::preview_outline_render::OutlineRender;

use super::types::TextCommandSurfaceStyle;

use crate::egui::text_surface::TextSurfacePaintPlan;

use crate::molecule::CollapsiblePanelAction;

pub(super) struct PreviewControlsOutput {
    pub(super) plan: TextSurfacePaintPlan,
    pub(super) submissions: Vec<NavigationSubmission>,
}

struct ControlsFrame<'a> {
    ui: &'a mut egui::Ui,
    lease: &'a mut PreviewControlsProjectionLease,
    style: &'a TextCommandSurfaceStyle,
    state: PreviewPanelState,
    output: PreviewControlsOutput,
    id: egui::Id,
    toolbar: egui::Rect,
    panel_bounds: egui::Rect,
}

#[cfg(test)]
#[path = "preview_controls_render_tests.rs"]
mod tests;

#[path = "preview_controls_render/render.rs"]
mod render;
use render::{activated, control};

#[path = "preview_controls_render/show.rs"]
mod show;
pub(super) use show::show;
