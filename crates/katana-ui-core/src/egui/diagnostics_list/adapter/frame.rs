//! Geometry and accumulated output for one diagnostics frame.

use super::super::paint::DiagnosticsPaint;
use super::super::types::{
    DiagnosticsListPaintPlan, DiagnosticsListStyle, EguiDiagnosticsListOutput,
};
use super::EguiDiagnosticsListAdapter;
use crate::molecule::{DiagnosticsGroupBy, DiagnosticsListRenderSnapshot};

pub(super) struct DiagnosticsFrame {
    pub style: DiagnosticsListStyle,
    pub scale: f32,
    pub surface: egui::Rect,
    pub header: egui::Rect,
    pub viewport: egui::Rect,
    pub controls_height: f32,
    pub row_heights: Vec<f32>,
    pub max_scroll_y: f32,
    pub plan: DiagnosticsListPaintPlan,
    pub output: EguiDiagnosticsListOutput,
}

impl DiagnosticsFrame {
    pub fn new(ui: &mut egui::Ui, snapshot: &DiagnosticsListRenderSnapshot) -> Self {
        let style = DiagnosticsListStyle::standard();
        let scope_height = if snapshot.scopes.is_empty() {
            0.0
        } else {
            style.scope_row_height
        };
        let controls_height = EguiDiagnosticsListAdapter::controls_height(snapshot, &style);
        let header_height = style.header_height + scope_height + controls_height;
        let viewport_height = style
            .viewport_height
            .min((ui.available_height() - header_height).max(1.0));
        let (surface, _) = ui.allocate_exact_size(
            egui::vec2(
                ui.available_width().max(1.0),
                header_height + viewport_height,
            ),
            egui::Sense::hover(),
        );
        let header =
            egui::Rect::from_min_size(surface.min, egui::vec2(surface.width(), header_height));
        let viewport = egui::Rect::from_min_size(
            egui::pos2(surface.left(), header.bottom()),
            egui::vec2(surface.width(), viewport_height),
        );
        let surface_bounds = DiagnosticsPaint::ui_rect(surface);
        let plan = DiagnosticsListPaintPlan {
            surface_bounds,
            operations: vec![DiagnosticsPaint::fill(
                surface_bounds,
                surface_bounds,
                style.background,
            )],
        };
        Self {
            style,
            scale: ui.ctx().pixels_per_point(),
            surface,
            header,
            viewport,
            controls_height,
            row_heights: Vec::new(),
            max_scroll_y: 0.0,
            plan,
            output: Self::empty_output(surface_bounds),
        }
    }

    fn empty_output(surface_bounds: crate::render_model::UiRect) -> EguiDiagnosticsListOutput {
        EguiDiagnosticsListOutput {
            events: Vec::new(),
            paint_plan: DiagnosticsListPaintPlan {
                surface_bounds,
                operations: Vec::new(),
            },
        }
    }

    pub fn refresh_rows(
        &mut self,
        adapter: &EguiDiagnosticsListAdapter,
        snapshot: &DiagnosticsListRenderSnapshot,
    ) {
        self.row_heights = snapshot
            .visible
            .visible_ids
            .iter()
            .map(|id| {
                snapshot
                    .items
                    .iter()
                    .find(|item| &item.id == id)
                    .map_or(self.style.row_height, |item| {
                        adapter.row_height(item, &snapshot.state.expanded_ids, &self.style)
                    })
            })
            .collect();
        let group_height = if snapshot.options.group_by == DiagnosticsGroupBy::None {
            0.0
        } else {
            snapshot.visible.groups.len() as f32 * self.style.scope_row_height
        };
        let content_height = if snapshot.state.bulk_preview_open {
            snapshot.items.len() as f32 * self.style.row_height
        } else {
            self.row_heights.iter().sum::<f32>() + group_height
        };
        self.max_scroll_y = (content_height - self.viewport.height()).max(0.0);
    }
}
