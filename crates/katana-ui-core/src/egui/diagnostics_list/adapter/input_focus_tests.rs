use super::super::EguiDiagnosticsListAdapter;
use super::super::keyboard_test_support::keyboard_frame;
use crate::molecule::{
    DiagnosticAction, DiagnosticId, DiagnosticItem, DiagnosticLocation, DiagnosticSeverity,
    DiagnosticsList, DiagnosticsListAction,
};

#[test]
fn process_keyboard_accepts_f8_without_diagnostics_focus() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-input-f8")
        .expect("diagnostics adapter should initialize");
    let mut diagnostics = DiagnosticsList::new("診断").item(DiagnosticItem::new(
        "item",
        DiagnosticSeverity::Error,
        "エラー",
        DiagnosticLocation::new("src/lib.rs", 1, 1),
    ));
    let output = keyboard_frame(&context, &mut adapter, &mut diagnostics, egui::Key::F8);

    assert_eq!(output.events.len(), 1);
}

#[test]
fn process_keyboard_ignores_local_keys_when_another_control_has_focus() {
    let context = egui::Context::default();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-input-ignore")
        .expect("diagnostics adapter should initialize");
    let mut diagnostics = DiagnosticsList::new("診断").item(
        DiagnosticItem::new(
            "item",
            DiagnosticSeverity::Error,
            "エラー",
            DiagnosticLocation::new("src/lib.rs", 1, 1),
        )
        .quickfix(DiagnosticAction::new("quickfix", "Quick fix")),
    );
    diagnostics.apply_action(DiagnosticsListAction::Select(DiagnosticId::new("item")));
    adapter.focused_item = Some("item".to_owned());
    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("other-control")));

    for key in [
        egui::Key::ArrowUp,
        egui::Key::ArrowDown,
        egui::Key::ArrowLeft,
        egui::Key::ArrowRight,
        egui::Key::Enter,
        egui::Key::Space,
    ] {
        let output = keyboard_frame(&context, &mut adapter, &mut diagnostics, key);

        assert_eq!(
            output.events.len(),
            0,
            "{key:?} should not be handled when another control has focus"
        );
    }
}

#[test]
fn process_keyboard_accepts_local_keys_when_item_has_focus() {
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-input-accept")
        .expect("diagnostics adapter should initialize");
    let context = egui::Context::default();

    for (key, selected, expanded_before_key_left) in [
        (egui::Key::ArrowUp, "next", false),
        (egui::Key::ArrowDown, "item", false),
        (egui::Key::ArrowLeft, "item", true),
        (egui::Key::ArrowRight, "item", false),
        (egui::Key::Enter, "item", false),
        (egui::Key::Space, "item", false),
    ] {
        let mut diagnostics = make_diagnostics();
        diagnostics.apply_action(DiagnosticsListAction::Select(DiagnosticId::new(selected)));
        if expanded_before_key_left {
            diagnostics.apply_action(DiagnosticsListAction::ToggleFixPreview(DiagnosticId::new(
                "item",
            )));
        }

        let mut expected = diagnostics.clone();
        let expected_events =
            expected.apply_action(DiagnosticsListAction::Keyboard(keyboard_action(key)));
        let expected_events_count = expected_events.len();

        adapter.focused_item = Some(selected.to_owned());
        context.memory_mut(|memory| memory.request_focus(adapter.id.with(selected)));
        let output = keyboard_frame(&context, &mut adapter, &mut diagnostics, key);

        assert_eq!(
            output.events.len(),
            expected_events_count,
            "{key:?} should be handled when focused"
        );
    }
}

fn make_diagnostics() -> DiagnosticsList {
    DiagnosticsList::new("診断")
        .item(
            DiagnosticItem::new(
                "item",
                DiagnosticSeverity::Error,
                "エラー",
                DiagnosticLocation::new("src/lib.rs", 1, 1),
            )
            .quickfix(DiagnosticAction::new("quickfix", "Quick fix")),
        )
        .item(DiagnosticItem::new(
            "next",
            DiagnosticSeverity::Warning,
            "警告",
            DiagnosticLocation::new("src/lib.rs", 1, 2),
        ))
}

fn keyboard_action(key: egui::Key) -> crate::molecule::DiagnosticKeyboardInput {
    match key {
        egui::Key::ArrowUp => crate::molecule::DiagnosticKeyboardInput::ArrowUp,
        egui::Key::ArrowDown => crate::molecule::DiagnosticKeyboardInput::ArrowDown,
        egui::Key::ArrowLeft => crate::molecule::DiagnosticKeyboardInput::ArrowLeft,
        egui::Key::ArrowRight => crate::molecule::DiagnosticKeyboardInput::ArrowRight,
        egui::Key::Enter => crate::molecule::DiagnosticKeyboardInput::Enter,
        egui::Key::Space => crate::molecule::DiagnosticKeyboardInput::Space,
        _ => unreachable!(),
    }
}
