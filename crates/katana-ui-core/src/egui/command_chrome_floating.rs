use super::EguiCommandChromeAdapter;
use super::command_chrome_artifact::EguiCommandChromeFloatingArtifactFrame;
use super::command_chrome_floating_interaction::{
    escape_dismiss_events, floating_pointer_exclusions, floating_toolbar_events, hovered_tooltip,
    outside_dismiss_events,
};
use super::command_chrome_floating_paint::{TooltipPaintSource, build_floating_paint_plan};
use super::command_chrome_paint::paint_command_chrome;
use super::command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeError,
    EguiCommandChromeFloatingFrameRecord, EguiCommandChromeFloatingOutput, EguiCommandChromeOutput,
};
use crate::molecule::command_chrome::{FloatingCommandToolbar, FloatingCommandToolbarEvent};
use crate::render_model::UiRect;

const TOOLTIP_PADDING_PX: u32 = 6;
const FLOATING_SURFACE_ID: &str = "kuc-floating-command-chrome";
pub(super) const FLOATING_PANEL_PADDING_PX: u32 = 10;
pub(super) const FLOATING_PANEL_BORDER_PX: u32 = 1;
pub(super) const FLOATING_PANEL_RADIUS_PX: u32 = 8;

impl EguiCommandChromeAdapter {
    pub fn show_floating_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        floating: &mut FloatingCommandToolbar,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
    ) -> Result<EguiCommandChromeFloatingOutput, EguiCommandChromeError> {
        let mut events = escape_dismiss_events(ui, floating);
        if !floating.is_open() {
            return Ok(self.empty_floating_output(events));
        }
        let Some(panel_bounds) = self.floating_panel_bounds(ui, floating, raster_style)? else {
            return Ok(self.empty_floating_output(events));
        };
        let toolbar_output =
            self.show_floating_panel(ui, floating, panel_bounds, raster_style, paint_style)?;
        if let Some(close_events) = outside_dismiss_events(ui, floating, &toolbar_output.record) {
            return Ok(self.empty_floating_output(close_events));
        }
        self.complete_floating_output(
            ui,
            floating,
            panel_bounds,
            toolbar_output,
            raster_style,
            paint_style,
            &mut events,
        )
    }

    fn empty_floating_output(
        &mut self,
        events: Vec<FloatingCommandToolbarEvent>,
    ) -> EguiCommandChromeFloatingOutput {
        self.floating_pointer_exclusions.clear();
        EguiCommandChromeFloatingOutput {
            record: None,
            events,
            artifact: None,
        }
    }

    fn floating_panel_bounds(
        &mut self,
        ui: &egui::Ui,
        floating: &mut FloatingCommandToolbar,
        raster_style: &CommandChromeRasterStyle,
    ) -> Result<Option<UiRect>, EguiCommandChromeError> {
        let measured = self.measure_toolbar(ui, floating.toolbar_model(), raster_style)?;
        let inset = FLOATING_PANEL_PADDING_PX
            .saturating_add(FLOATING_PANEL_BORDER_PX)
            .saturating_mul(2);
        let panel = crate::interaction::placement::Size::new(
            measured.width.saturating_add(inset),
            measured.height.saturating_add(inset),
        );
        let _ = floating.synchronize_measured_panel(panel);
        Ok(floating
            .bounds_model()
            .map(|bounds| UiRect::new(bounds.x, bounds.y, bounds.width, bounds.height)))
    }

    fn show_floating_panel(
        &mut self,
        ui: &mut egui::Ui,
        floating: &mut FloatingCommandToolbar,
        panel_bounds: UiRect,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
    ) -> Result<EguiCommandChromeOutput, EguiCommandChromeError> {
        let area_id = ui.scope_id().with(FLOATING_SURFACE_ID);
        let mut panel_ui = ui.new_child(
            egui::UiBuilder::new()
                .scope_id(area_id)
                .max_rect(egui_rect(panel_bounds)),
        );
        panel_ui.set_min_size(egui::vec2(
            panel_bounds.width as f32,
            panel_bounds.height as f32,
        ));
        let mut toolbar_ui = panel_ui
            .new_child(egui::UiBuilder::new().max_rect(egui_rect(inset_panel(panel_bounds))));
        self.show_toolbar_unpainted(
            &mut toolbar_ui,
            floating.toolbar_model_mut(),
            raster_style,
            paint_style,
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::FloatingToolbar,
        )
    }

    fn complete_floating_output(
        &mut self,
        ui: &mut egui::Ui,
        floating: &FloatingCommandToolbar,
        panel_bounds: UiRect,
        toolbar_output: EguiCommandChromeOutput,
        raster_style: &CommandChromeRasterStyle,
        paint_style: &CommandChromePaintStyle,
        events: &mut Vec<FloatingCommandToolbarEvent>,
    ) -> Result<EguiCommandChromeFloatingOutput, EguiCommandChromeError> {
        events.extend(floating_toolbar_events(toolbar_output.events));
        let tooltip = hovered_tooltip(ui, floating, &toolbar_output.record.actions)
            .map(|(text, action_bounds)| {
                self.floating_tooltip(ui, &text, action_bounds, raster_style)
            })
            .transpose()?;
        let record = EguiCommandChromeFloatingFrameRecord {
            surface_id: FLOATING_SURFACE_ID.to_string(),
            anchor_bounds: core_rect(floating.layout_model().anchor),
            panel_bounds,
            toolbar: toolbar_output.record,
            tooltip_bounds: tooltip.as_ref().map(TooltipPaintSource::bounds),
            tooltip_raster_identity: tooltip
                .as_ref()
                .map(|value| value.raster_identity().to_string()),
        };
        self.floating_pointer_exclusions = floating_pointer_exclusions(&record);
        let paint_plan = build_floating_paint_plan(
            panel_bounds,
            &toolbar_output.artifact.paint_plan,
            tooltip.as_ref(),
            paint_style,
        );
        let artifact =
            EguiCommandChromeFloatingArtifactFrame::new(record.clone(), paint_plan, events.clone());
        paint_command_chrome(ui, &mut self.textures, &artifact.paint_plan);
        Ok(EguiCommandChromeFloatingOutput {
            record: Some(record),
            events: events.clone(),
            artifact: Some(artifact),
        })
    }

    fn floating_tooltip(
        &mut self,
        ui: &mut egui::Ui,
        text: &str,
        action_bounds: UiRect,
        raster_style: &CommandChromeRasterStyle,
    ) -> Result<TooltipPaintSource, EguiCommandChromeError> {
        let raster = self.raster_label(text, raster_style, ui.ctx().pixels_per_point())?;
        let bounds = UiRect::new(
            action_bounds.x,
            action_bounds
                .y
                .saturating_add_unsigned(action_bounds.height)
                .saturating_add(TOOLTIP_PADDING_PX as i32),
            raster
                .width
                .saturating_add(TOOLTIP_PADDING_PX.saturating_mul(2)),
            raster
                .height
                .saturating_add(TOOLTIP_PADDING_PX.saturating_mul(2)),
        );
        let text_bounds = UiRect::new(
            bounds.x.saturating_add_unsigned(TOOLTIP_PADDING_PX),
            bounds.y.saturating_add_unsigned(TOOLTIP_PADDING_PX),
            raster.width,
            raster.height,
        );
        Ok(TooltipPaintSource::new(bounds, text_bounds, raster))
    }
}

fn egui_rect(bounds: UiRect) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(bounds.x as f32, bounds.y as f32),
        egui::vec2(bounds.width as f32, bounds.height as f32),
    )
}

fn core_rect(bounds: crate::interaction::placement::Rect) -> UiRect {
    UiRect::new(bounds.x, bounds.y, bounds.width, bounds.height)
}

fn inset_panel(bounds: UiRect) -> UiRect {
    let inset = FLOATING_PANEL_PADDING_PX.saturating_add(FLOATING_PANEL_BORDER_PX);
    UiRect::new(
        bounds.x.saturating_add(inset as i32),
        bounds.y.saturating_add(inset as i32),
        bounds.width.saturating_sub(inset.saturating_mul(2)),
        bounds.height.saturating_sub(inset.saturating_mul(2)),
    )
}
