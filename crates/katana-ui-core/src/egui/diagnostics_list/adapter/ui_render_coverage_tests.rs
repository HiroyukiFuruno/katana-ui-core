use super::super::paint::DiagnosticsPaint;

use super::super::types::{
    DiagnosticsListPaintOperationKind, DiagnosticsListStyle, EguiDiagnosticsListOutput,
};

use super::EguiDiagnosticsListAdapter;

use crate::molecule::{
    CodeDiff, CodeDiffLine, CodeDiffLineKind, DiagnosticAction, DiagnosticFixPreview,
    DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList,
    DiagnosticsListAction, DiagnosticsListEvent,
};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(900.0, 280.0);

const ERROR_LINE: u32 = 3;

const ERROR_COLUMN: u32 = 8;

const WARNING_LINE: u32 = 5;

const WARNING_COLUMN: u32 = 2;

#[test]
fn supplemental_control_emits_its_specific_event_only_inside_the_row() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("supplemental-row").expect("adapter initializes");
    let mut diagnostics = grouped_diagnostics();
    let initial = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    let surface = DiagnosticsPaint::egui_rect(initial.paint_plan.surface_bounds);
    let style = DiagnosticsListStyle::standard();
    let row_y =
        surface.top() + style.header_height + style.scope_row_height + style.row_height / 2.0;
    let output = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click(egui::pos2(surface.right() - 170.0, row_y)),
    );
    assert!(output.events.iter().any(|event| matches!(
        event,
        DiagnosticsListEvent::SupplementalActionRequested { id, action_id }
            if id.as_str() == "error" && action_id == "detail"
    )));
}

fn control_center(
    adapter: &EguiDiagnosticsListAdapter,
    output: &EguiDiagnosticsListOutput,
    label: &str,
) -> egui::Pos2 {
    let index = adapter
        .raster_evidence()
        .iter()
        .position(|evidence| evidence.text == label)
        .expect("requested control has rendered text");
    let operation = output
        .paint_plan
        .operations
        .iter()
        .filter(|operation| {
            matches!(
                operation.kind,
                DiagnosticsListPaintOperationKind::Texture { .. }
            )
        })
        .nth(index)
        .expect("rendered text retains its matching paint operation");
    DiagnosticsPaint::egui_rect(operation.clip_bounds).center()
}

fn preview_diff() -> CodeDiff {
    CodeDiff::new("Fix preview")
        .line(CodeDiffLine {
            old_number: Some(1),
            new_number: None,
            kind: CodeDiffLineKind::Removed,
            text: "old".to_owned(),
        })
        .line(CodeDiffLine {
            old_number: None,
            new_number: Some(1),
            kind: CodeDiffLineKind::Added,
            text: "new".to_owned(),
        })
}

#[path = "ui_render_coverage_tests/grouped_typed.rs"]
mod grouped_typed;
use grouped_typed::{click, frame, grouped_diagnostics};
