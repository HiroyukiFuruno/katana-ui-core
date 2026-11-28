#[path = "toolbar/action.rs"]
mod action;
#[path = "toolbar/frame.rs"]
mod frame;
#[path = "toolbar/response.rs"]
mod response;

use super::command_chrome_dropdown::show_dropdown;
use super::command_chrome_presentation::{frame_bounds, toolbar_size};
use super::command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeAdapter,
    EguiCommandChromeError, EguiCommandChromeOutput,
};
use crate::molecule::command_chrome::CommandChromeToolbar;
use frame::ToolbarFrame;

impl EguiCommandChromeAdapter {
    pub(super) fn show_toolbar_unpainted(
        &mut self,
        ui: &mut egui::Ui,
        toolbar: &mut CommandChromeToolbar,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
        target_class: crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass,
    ) -> Result<EguiCommandChromeOutput, EguiCommandChromeError> {
        let start = ui.cursor().min;
        let actions = toolbar.actions().to_vec();
        let display_mode = toolbar.display_mode_model();
        let rendered = actions
            .iter()
            .map(|action| self.render_action(ui, action, display_mode, raster_style))
            .collect::<Result<Vec<_>, _>>()?;
        let size = toolbar_size(ui, &rendered);
        let mut frame = ToolbarFrame::default();
        let rendered = ui.allocate_ui_with_layout(
            size,
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| -> Result<(), EguiCommandChromeError> {
                for (action, rendered) in actions.iter().zip(rendered) {
                    frame.render_action(
                        self,
                        ui,
                        toolbar,
                        action,
                        rendered,
                        raster_style,
                        target_class,
                    )?;
                }
                Ok(())
            },
        );
        rendered.inner?;
        let bounds = frame_bounds(start, &frame.frames);
        let dropdown = show_dropdown(
            self,
            ui,
            toolbar,
            bounds,
            &frame.prepared_dropdowns,
            paint_style,
            &mut frame.events,
        );
        frame.apply_keyboard(ui, toolbar);
        Ok(frame.finish(toolbar, bounds, dropdown, paint_style))
    }
}
