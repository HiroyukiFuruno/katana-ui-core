use super::discard_delivery_contract::{
    RecordingForwarder, accesskit_bounds, pointer_button, root, run_frame,
};
use super::*;
use crate::atom::TextAreaEvent;
use crate::text_surface::TextSurfaceEvent;
const DOCUMENT_LABEL: &str = "Discard delivery document";
#[test]
fn discarded_text_ime_and_selection_are_forwarded_once_from_the_confirmed_public_root_frame() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = root();
    focus_document(&context, &mut root);
    let (_, confirmed) = run_frame(&context, &mut root, text_ime_selection_input(), true);

    let mut forwarder = RecordingForwarder::default();
    assert!(confirmed.forward_events_once(&mut forwarder).is_ok());
    assert_initial_events(&forwarder.text_events);
    assert!(confirmed.forward_events_once(&mut forwarder).is_err());

    let (_, later_discard) = run_frame(
        &context,
        &mut root,
        vec![egui::Event::Text("U".into())],
        true,
    );
    assert!(later_discard.forward_events_once(&mut forwarder).is_ok());
    assert_eq!(text_input_count(&forwarder.text_events, "T"), 1);
    assert_eq!(text_input_count(&forwarder.text_events, "U"), 1);
    let forwarded = forwarder.text_events.clone();

    let (_, repaint) = run_frame(&context, &mut root, Vec::new(), false);
    assert!(repaint.forward_events_once(&mut forwarder).is_ok());
    assert_eq!(forwarder.text_events, forwarded);
    assert_eq!(forwarder.batches, 3);
}

fn text_input_count(events: &[TextSurfaceEvent], expected: &str) -> usize {
    events
        .iter()
        .filter(|event| {
            matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::TextInput(text)) if text == expected)
        })
        .count()
}

fn focus_document(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot) {
    let (initial, _) = run_frame(context, root, Vec::new(), false);
    let document = accesskit_bounds(&initial, DOCUMENT_LABEL);
    let _ = run_frame(
        context,
        root,
        vec![pointer_button(document.center(), true)],
        false,
    );
    let _ = run_frame(
        context,
        root,
        vec![pointer_button(document.center(), false)],
        false,
    );
    let _ = run_frame(context, root, Vec::new(), false);
}

fn text_ime_selection_input() -> Vec<egui::Event> {
    vec![
        egui::Event::Text("T".into()),
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".into(),
            active_range_chars: None,
        }),
        egui::Event::Ime(egui::ImeEvent::Commit("確".into())),
        egui::Event::Key {
            key: egui::Key::ArrowLeft,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn assert_initial_events(events: &[TextSurfaceEvent]) {
    assert_eq!(text_input_count(events, "T"), 1);
    assert_eq!(
        count_events(events, |event| matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::ImeComposition(_))
        )),
        1
    );
    assert_eq!(
        count_events(events, |event| matches!(event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(text)) if text == "確")),
        1
    );
    assert_eq!(
        count_events(events, |event| matches!(
            event,
            TextSurfaceEvent::SelectionChanged { .. }
        )),
        3
    );
}

fn count_events(
    events: &[TextSurfaceEvent],
    predicate: impl Fn(&TextSurfaceEvent) -> bool,
) -> usize {
    events.iter().filter(|event| predicate(event)).count()
}
