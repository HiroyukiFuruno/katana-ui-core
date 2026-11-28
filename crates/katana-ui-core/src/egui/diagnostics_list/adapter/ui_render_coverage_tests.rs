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

fn frame(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    events: Vec<egui::Event>,
) -> EguiDiagnosticsListOutput {
    let mut result = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = Some(adapter.show(ui, diagnostics));
            });
        },
    );
    result
        .expect("diagnostics frame must execute")
        .expect("diagnostics frame must create a paint plan")
}

fn click(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn grouped_diagnostics() -> DiagnosticsList {
    DiagnosticsList::new("Diagnostics")
        .item(
            DiagnosticItem::new(
                "error",
                DiagnosticSeverity::Error,
                "error message",
                DiagnosticLocation::new("src/error.rs", ERROR_LINE, ERROR_COLUMN),
            )
            .quickfix(DiagnosticAction::new("fix", "Fix error"))
            .fix_preview(DiagnosticFixPreview::new(preview_diff()))
            .supplemental_action(DiagnosticAction::new("detail", "Details")),
        )
        .item(DiagnosticItem::new(
            "warning",
            DiagnosticSeverity::Warning,
            "warning message",
            DiagnosticLocation::new("src/warning.rs", WARNING_LINE, WARNING_COLUMN),
        ))
}

#[test]
fn grouped_controls_and_headers_emit_typed_events_at_their_numeric_bounds() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("grouped-controls").expect("adapter initializes");
    let mut diagnostics = grouped_diagnostics();
    let _ = diagnostics.apply_action(DiagnosticsListAction::SetGroupBy(
        DiagnosticsGroupBy::Severity,
    ));

    let initial = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    let collapse_target = control_center(&adapter, &initial, "すべて折りたたむ");
    let collapse = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click(collapse_target),
    );
    assert!(collapse.events.iter().any(|event| matches!(
        event,
        DiagnosticsListEvent::GroupExpansionChanged {
            expanded: false,
            ..
        }
    )));

    let refreshed = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    let group = diagnostics.render_snapshot().visible.groups[0].clone();
    let label = format!("+ {} ({})", group.key, group.count);
    let group_target = control_center(&adapter, &refreshed, &label);
    let group_toggle = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click(group_target),
    );
    assert!(group_toggle.events.iter().any(|event| matches!(
        event,
        DiagnosticsListEvent::GroupExpansionChanged { expanded: true, .. }
    )));
    assert!(refreshed.paint_plan.surface_bounds.width > 0);
}

#[test]
fn bulk_preview_and_expanded_item_render_real_text_and_typed_actions() {
    let context = egui::Context::default();
    let mut adapter =
        EguiDiagnosticsListAdapter::new("bulk-and-preview").expect("adapter initializes");
    let mut diagnostics = grouped_diagnostics();
    let initial = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    let preview_target = control_center(&adapter, &initial, "一括修正のプレビュー");
    let opened = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        click(preview_target),
    );
    assert!(
        opened
            .events
            .iter()
            .any(|event| matches!(event, DiagnosticsListEvent::BulkFixPreviewOpened))
    );
    let _ = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("適用対象"))
    );

    let _ = diagnostics.apply_action(DiagnosticsListAction::CancelBulkPreview);
    let _ = diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(
        crate::molecule::DiagnosticId::new("error"),
    ));
    let _ = frame(&context, &mut adapter, &mut diagnostics, Vec::new());
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("error message"))
    );
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .any(|evidence| evidence.text.contains("old"))
    );
}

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
