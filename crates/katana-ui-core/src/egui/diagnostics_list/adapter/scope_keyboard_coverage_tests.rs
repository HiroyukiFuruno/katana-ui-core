use super::*;
use crate::egui::diagnostics_list::DiagnosticsTargetIdentity;
use crate::molecule::{DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList};

#[test]
fn stale_scope_focus_is_surrendered_when_the_scope_projection_changes() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("stale-scope-focus")
        .expect("diagnostics adapter initializes");
    let diagnostics = DiagnosticsList::new("Diagnostics")
        .scope("current", "Current", "Current diagnostics")
        .item(DiagnosticItem::new(
            "diagnostic",
            DiagnosticSeverity::Warning,
            "warning",
            DiagnosticLocation::new("src/lib.rs", 1, 1),
        ));
    let snapshot = diagnostics.render_snapshot();
    adapter.focused_scope = Some("removed".to_owned());
    context.memory_mut(|memory| {
        memory.request_focus(adapter.id.with(DiagnosticsTargetIdentity::scope("removed")));
    });

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            adapter.clear_stale_focus(ui, &snapshot);
        });
    });

    assert!(adapter.focused_scope.is_none());
    assert!(context.memory(|memory| memory.focused()).is_none());
}

#[test]
fn stale_item_focus_is_surrendered_when_the_visible_projection_changes() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("stale-item-focus")
        .expect("diagnostics adapter initializes");
    let diagnostics = DiagnosticsList::new("Diagnostics").item(DiagnosticItem::new(
        "current",
        DiagnosticSeverity::Warning,
        "warning",
        DiagnosticLocation::new("src/lib.rs", 1, 1),
    ));
    let snapshot = diagnostics.render_snapshot();
    adapter.focused_item = Some("removed".to_owned());
    context.memory_mut(|memory| memory.request_focus(adapter.id.with("removed")));

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            adapter.clear_stale_focus(ui, &snapshot);
        });
    });

    assert!(adapter.focused_item.is_none());
    assert!(context.memory(|memory| memory.focused()).is_none());
}
