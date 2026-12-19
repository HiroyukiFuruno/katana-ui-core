use super::command_support::*;

use super::root_frame_support::*;

use super::search_support_tail::*;

use super::support::*;

use super::*;

use crate::egui::text_command_surface::{
    SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection, SanitizedCommandTarget,
};

const SELECTION_HORIZONTAL_INSET: f32 = 8.0;

#[test]
fn readonly_raw_text_and_ime_do_not_mutate_but_pointer_selection_remains_available() {
    let mut root = SanitizedDocumentRootFactory::new()
        .retain(input(1, b"readonly-input", "本文 ⭐️").with_readonly(true))
        .expect("retain succeeds");
    let context = egui::Context::default();

    let (_, initial) = run_root_frame_events(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
    );
    let content = initial.output.evidence_text.record.frame.content_bounds;
    let start = egui::pos2(
        content.x as f32 + SELECTION_HORIZONTAL_INSET,
        content.y as f32 + content.height as f32 / 2.0,
    );
    let end = egui::pos2(
        content.x as f32 + content.width as f32 - SELECTION_HORIZONTAL_INSET,
        start.y,
    );
    let midpoint = egui::pos2(content.x as f32 + content.width as f32 / 2.0, start.y);

    let _ = run_root_frame_events(&context, &mut root, vec![pointer_button(start, true)]);
    let _ = run_root_frame_events(&context, &mut root, vec![pointer_button(start, false)]);
    let (_, focused) = run_root_frame_events(&context, &mut root, Vec::new());
    assert_readonly_input_focused(&focused);
    assert_readonly_rejects_text_and_ime(&context, &mut root);

    let _ = run_root_frame_events(&context, &mut root, vec![pointer_button(start, true)]);
    let _ = run_root_frame_events(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(midpoint)],
    );
    let _ = run_root_frame_events(&context, &mut root, vec![egui::Event::PointerMoved(end)]);
    let (_, selected) =
        run_root_frame_events(&context, &mut root, vec![pointer_button(end, false)]);
    let range = selected
        .output
        .evidence_text
        .record
        .frame
        .selection
        .range
        .ordered();
    assert!(range.start < range.end);
    assert_eq!(root.process.input.snapshot, "本文 ⭐️");
}

fn assert_readonly_rejects_text_and_ime(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
) {
    for events in [
        vec![egui::Event::Text("追加入力 ⭐️".to_string())],
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "下書き ⭐️".to_string(),
            active_range_chars: None,
        })],
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "確定 ⭐️".to_string(),
        ))],
    ] {
        let (_, frame) = run_root_frame_events(context, root, events);
        assert_eq!(root.process.input.snapshot, "本文 ⭐️");
        assert!(!frame.output.evidence_text.events.iter().any(|event| {
            matches!(
                event,
                crate::text_surface::TextSurfaceEvent::TextArea(
                    crate::atom::TextAreaEvent::TextInput(_)
                        | crate::atom::TextAreaEvent::ImeComposition(_)
                        | crate::atom::TextAreaEvent::ImeCommit(_)
                        | crate::atom::TextAreaEvent::Change(_)
                )
            )
        }));
    }
}

#[path = "readonly/accessibility.rs"]
mod accessibility;
use accessibility::assert_readonly_input_focused;
