//! Frame composition for the retained diagnostics adapter.
use super::super::types::{EguiDiagnosticsListError, EguiDiagnosticsListOutput};
use super::frame::DiagnosticsFrame;
use super::{DiagnosticsRenderLayout, EguiDiagnosticsListAdapter};
use crate::molecule::DiagnosticsList;

impl EguiDiagnosticsListAdapter {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        diagnostics: &mut DiagnosticsList,
    ) -> Result<EguiDiagnosticsListOutput, EguiDiagnosticsListError> {
        self.last_paint_plan = None;
        self.raster_evidence.clear();
        let mut frame = DiagnosticsFrame::new(ui, &diagnostics.render_snapshot());
        self.render_header(ui, diagnostics, &mut frame)?;
        frame.refresh_rows(self, &diagnostics.render_snapshot());
        self.process_scroll(ui, &frame);
        self.render_content(ui, diagnostics, &mut frame)?;
        self.process_keyboard(
            ui,
            &mut frame.output,
            &frame.row_heights,
            frame.viewport,
            frame.max_scroll_y,
            diagnostics,
        );
        self.process_focus_closure(ui, &mut frame.output, frame.surface, diagnostics);
        self.paint_plan(ui, &frame.plan);
        self.last_paint_plan = Some(frame.plan);
        frame.output.paint_plan = self
            .last_paint_plan
            .clone()
            .ok_or(EguiDiagnosticsListError::PaintPlanNotProduced)?;
        Ok(frame.output)
    }

    fn render_header(
        &mut self,
        ui: &mut egui::Ui,
        diagnostics: &mut DiagnosticsList,
        frame: &mut DiagnosticsFrame,
    ) -> Result<(), EguiDiagnosticsListError> {
        let header = frame.header;
        let title_bounds = egui::Rect::from_min_size(
            header.min,
            egui::vec2(header.width(), frame.style.header_height),
        );
        self.paint_text(
            &mut frame.plan,
            title_bounds,
            &diagnostics.render_snapshot().label,
            &frame.style,
            frame.scale,
        )?;
        self.render_scopes_and_severity(
            ui,
            &mut frame.plan,
            &mut frame.output,
            diagnostics,
            &frame.style,
            egui::Rect::from_min_max(
                header.min,
                egui::pos2(header.right(), header.bottom() - frame.controls_height),
            ),
            frame.scale,
        )?;
        self.render_controls(
            ui,
            &mut frame.plan,
            &mut frame.output,
            diagnostics,
            &frame.style,
            egui::Rect::from_min_max(
                egui::pos2(header.left(), header.bottom() - frame.controls_height),
                header.max,
            ),
            frame.scale,
        )
    }

    fn render_content(
        &mut self,
        ui: &mut egui::Ui,
        diagnostics: &mut DiagnosticsList,
        frame: &mut DiagnosticsFrame,
    ) -> Result<(), EguiDiagnosticsListError> {
        if diagnostics.render_snapshot().state.bulk_preview_open {
            return self.render_bulk_rows(
                &mut frame.plan,
                frame.viewport,
                diagnostics,
                &frame.style,
                frame.scale,
            );
        }
        self.render_group_headers(
            ui,
            &mut frame.plan,
            &mut frame.output,
            diagnostics,
            &frame.style,
            frame.viewport,
            &frame.row_heights,
            frame.scale,
        )?;
        frame.refresh_rows(self, &diagnostics.render_snapshot());
        self.scroll_y = self.scroll_y.clamp(0.0, frame.max_scroll_y);
        self.render_items(
            ui,
            &mut frame.plan,
            &mut frame.output,
            DiagnosticsRenderLayout {
                style: &frame.style,
                surface: frame.surface,
                header: frame.header,
                viewport: frame.viewport,
                row_heights: &frame.row_heights,
                scale: frame.scale,
            },
            diagnostics,
        )
    }
}
