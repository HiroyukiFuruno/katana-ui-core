//! Root composition for text command surface child adapters.

use crate::egui::text_command_surface::types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    EguiTextCommandSurfaceOutput, RootChildOutputs, TextCommandSurfaceStyle,
};
use crate::egui::text_surface::{EguiTextSurfaceError, OrderedKeyboardInput};
use crate::render_model::UiRect;

impl EguiTextCommandSurfaceAdapter {
    pub(crate) fn show_with_tab_strip(
        &mut self,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        tab_strip: Option<&mut super::tab_strip_retained::TabStripRetainedState>,
        status_bar: Option<&mut crate::molecule::StatusBar>,
        diagnostics_list: Option<&mut crate::molecule::DiagnosticsList>,
        editor_viewport: Option<&mut super::EditorViewportProjectionLease>,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
    ) -> Result<EguiTextCommandSurfaceOutput, EguiTextCommandSurfaceError> {
        let mut frame = frame::CompositionFrame::begin(
            self,
            ui,
            surface,
            style,
            frame::CompositionMounts {
                tab_strip,
                status_bar,
                diagnostics_list,
                editor_viewport,
            },
        )?;
        frame.header(self, ui, surface, style)?;
        let text = frame.body(self, ui, surface, style, ordered)?;
        frame.footer(self, ui, style)?;
        frame.overlays(self, ui, surface, &text, style)?;
        Ok(frame.finish(ui, text))
    }
}

mod frame;
mod helpers;
mod layout;
mod overlays;
mod search;

#[cfg(test)]
#[path = "composition_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "composition_preview_tests.rs"]
mod preview_tests;

fn begin_metrics_frame(
    adapter: &EguiTextCommandSurfaceAdapter,
    pixels_per_point: f32,
) -> Result<(), EguiTextCommandSurfaceError> {
    adapter
        .metrics
        .borrow_mut()
        .begin(pixels_per_point)
        .map_err(|error| EguiTextCommandSurfaceError::Text(EguiTextSurfaceError::from(error)))
}

fn selection_for(surface: &EguiTextCommandSurface) -> (usize, usize) {
    (
        surface.text.state().text_area.selection.start,
        surface.text.state().text_area.selection.end,
    )
}

fn ui_rect(rect: egui::Rect) -> UiRect {
    UiRect::new(
        rect.min.x.round() as i32,
        rect.min.y.round() as i32,
        rect.width().round().max(0.0) as u32,
        rect.height().round().max(0.0) as u32,
    )
}
