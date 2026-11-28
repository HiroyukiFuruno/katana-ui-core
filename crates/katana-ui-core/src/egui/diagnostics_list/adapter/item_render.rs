//! Row child controls and label/preview painting.
use super::super::types::EguiDiagnosticsListError;
use super::EguiDiagnosticsListAdapter;
use super::controls::DiagnosticsControl;
use super::item_controls::DisclosureRenderContext;
use super::items::DiagnosticRow;
use crate::molecule::DiagnosticsListAction;

const SUPPLEMENTAL_RIGHT_INSET: f32 = 220.0;
const SUPPLEMENTAL_WIDTH: f32 = 100.0;

impl EguiDiagnosticsListAdapter {
    pub(super) fn row_disclosure(
        &mut self,
        ui: &mut egui::Ui,
        row: &mut DiagnosticRow<'_>,
    ) -> Result<bool, EguiDiagnosticsListError> {
        let clipped = row.bounds.intersect(row.layout.viewport);
        let bounds = egui::Rect::from_min_size(
            egui::pos2(
                clipped.left() + super::super::paint::DIAGNOSTICS_SMALL_INSET,
                clipped.top() + super::super::paint::DIAGNOSTICS_DISCLOSURE_TOP_INSET,
            ),
            egui::vec2(
                super::super::paint::DIAGNOSTICS_DISCLOSURE_WIDTH,
                (clipped.height() - super::super::paint::DIAGNOSTICS_DISCLOSURE_HEIGHT_INSET)
                    .max(0.0),
            ),
        )
        .intersect(clipped)
        .intersect(row.layout.viewport);
        let response = ui.interact(
            bounds,
            self.id.with((row.item.id.as_str(), "disclosure")),
            if row.item.fix_preview.is_some() {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            },
        );
        if row.item.fix_preview.is_none() {
            return Ok(false);
        }
        self.render_disclosure(
            ui,
            DisclosureRenderContext {
                plan: row.plan,
                output: row.output,
                diagnostics: row.diagnostics,
                item: row.item,
                expanded: row.expanded,
                bounds,
                response,
                style: row.layout.style,
                scale: row.layout.scale,
            },
        )
    }

    pub(super) fn row_supplemental(
        &mut self,
        ui: &mut egui::Ui,
        row: &mut DiagnosticRow<'_>,
    ) -> Result<bool, EguiDiagnosticsListError> {
        let Some(action) = &row.item.supplemental_action else {
            return Ok(false);
        };
        let clipped = row.bounds.intersect(row.layout.viewport);
        let bounds = egui::Rect::from_min_size(
            egui::pos2(clipped.right() - SUPPLEMENTAL_RIGHT_INSET, clipped.top()),
            egui::vec2(SUPPLEMENTAL_WIDTH, row.layout.style.row_height),
        )
        .intersect(clipped);
        let before = row.output.events.len();
        self.control(
            ui,
            row.plan,
            row.output,
            row.diagnostics,
            row.layout.style,
            row.layout.scale,
            DiagnosticsControl {
                bounds,
                kind: "supplemental",
                key: row.item.id.as_str(),
                label: &action.label,
                action: Some(DiagnosticsListAction::SupplementalAction {
                    id: row.item.id.clone(),
                    action_id: action.id.clone(),
                }),
            },
        )?;
        Ok(row.output.events.len() != before)
    }

    pub(super) fn paint_row(
        &mut self,
        row: &mut DiagnosticRow<'_>,
    ) -> Result<(), EguiDiagnosticsListError> {
        let item = row.item;
        let bounds = row.bounds.intersect(row.layout.viewport);
        let style = row.layout.style;
        let location = format!(
            "{}:{}:{}",
            item.location.file, item.location.line, item.location.column
        );
        let text = format!("{:?}: {}  {}", item.severity, item.message, location);
        self.paint_text(row.plan, bounds, &text, style, row.layout.scale)?;
        if let Some(preview) = item.fix_preview.as_ref().filter(|_| row.expanded) {
            let preview_bounds = egui::Rect::from_min_size(
                egui::pos2(
                    bounds.left() + super::super::paint::DIAGNOSTICS_PREVIEW_LEFT_INSET,
                    bounds.top() + style.row_height,
                ),
                egui::vec2(
                    bounds.width() - super::super::paint::DIAGNOSTICS_PREVIEW_RIGHT_INSET,
                    (Self::item_preview_height(item, style) - style.preview_padding).max(1.0),
                ),
            );
            self.paint_preview(
                row.plan,
                row.layout.viewport,
                preview_bounds,
                preview,
                style,
                row.layout.scale,
            )?;
        }
        Ok(())
    }
}
