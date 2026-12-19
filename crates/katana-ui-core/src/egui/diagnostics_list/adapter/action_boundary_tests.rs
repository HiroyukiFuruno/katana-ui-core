use super::super::paint::DiagnosticsPaint;

use super::super::types::{DiagnosticsListStyle, EguiDiagnosticsListOutput};

use super::EguiDiagnosticsListAdapter;

use crate::molecule::{
    CodeDiff, DiagnosticAction, DiagnosticFixPreview, DiagnosticItem, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsList, DiagnosticsListEvent,
};

const TEST_SCREEN_SIZE: egui::Vec2 = egui::vec2(900.0, 240.0);

const EXTRA_ITEM_COUNT: u32 = 5;

#[test]
fn focused_quickfix_activates_once_for_enter_and_space_from_real_egui_input() {
    for key in [egui::Key::Enter, egui::Key::Space] {
        let context = egui::Context::default();
        let mut adapter = EguiDiagnosticsListAdapter::new(("diagnostics-quickfix-keyboard", key))
            .expect("diagnostics adapter should initialize");
        let mut diagnostics = quickfix_diagnostics();
        let quickfix_id = adapter.id.with(("quick", "quickfix"));
        let _ = run_show_frame(&context, &mut adapter, &mut diagnostics, Vec::new());

        for _ in 0..12 {
            if context.memory(|memory| memory.focused()) == Some(quickfix_id) {
                break;
            }
            let _ = run_show_frame(
                &context,
                &mut adapter,
                &mut diagnostics,
                vec![key_event(egui::Key::Tab)],
            );
        }
        assert_eq!(
            context.memory(|memory| memory.focused()),
            Some(quickfix_id),
            "Tab must focus the quickfix before {key:?} activation"
        );

        let output = run_show_frame(
            &context,
            &mut adapter,
            &mut diagnostics,
            vec![key_event(key)],
        );
        assert_eq!(
            output
                .events
                .iter()
                .filter(|event| {
                    matches!(event, DiagnosticsListEvent::DiagnosticFixApplied { id } if id.as_str() == "quick")
                })
                .count(),
            1,
            "{key:?} activates the focused quickfix exactly once"
        );
    }
}

#[path = "action_boundary_tests/diagnostics_disclosure.rs"]
mod diagnostics_disclosure;
use diagnostics_disclosure::{key_event, quickfix_diagnostics, run_show_frame};
