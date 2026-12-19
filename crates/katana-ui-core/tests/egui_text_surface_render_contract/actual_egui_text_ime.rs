use super::*;

#[test]
fn actual_egui_text_ime_clipboard_and_history_events_stay_typed() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));

    let typed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Text("⭐️".to_string())],
    );
    assert!(typed.is_ok());
    let Some(typed) = typed.ok() else {
        return;
    };
    assert_eq!("日本語 ⭐️⭐️", surface.state().text_area.value);
    assert!(typed.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::EmojiInput {
            grapheme_count: 1
        })
    )));

    let preedit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".to_string(),
            active_range_chars: None,
        })],
    );
    assert!(preedit.is_ok());
    let Some(preedit) = preedit.ok() else {
        return;
    };
    assert!(preedit.record.frame.preedit.is_some());
    assert_ne!(typed.record.raster_identity, preedit.record.raster_identity);
    let committed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
    );
    assert!(committed.is_ok());
    assert!(surface.state().text_area.composition.is_none());
    assert!(surface.state().text_area.value.ends_with("⭐️"));

    let _ = surface.apply_action(TextSurfaceAction::TextArea(
        katana_ui_core::atom::TextAreaAction::Select(katana_ui_core::atom::TextAreaSelection {
            start: 0,
            end: "日".len(),
        }),
    ));
    let copied = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Copy],
    );
    assert!(copied.is_ok());
    let Some(copied) = copied.ok() else {
        return;
    };
    assert!(
        copied
            .events
            .contains(&TextSurfaceEvent::ClipboardRequested {
                operation: TextSurfaceClipboardOperation::Copy,
                selection_start: 0,
                selection_end: "日".len(),
            })
    );
    let history = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        }],
    );
    assert!(history.is_ok());
    let Some(history) = history.ok() else {
        return;
    };
    assert!(history.events.contains(&TextSurfaceEvent::HistoryRequested(
        katana_ui_core::text_surface::TextSurfaceHistoryOperation::Undo,
    )));
}

pub(super) fn pointer_button(
    pos: egui::Pos2,
    button: egui::PointerButton,
    pressed: bool,
) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}
