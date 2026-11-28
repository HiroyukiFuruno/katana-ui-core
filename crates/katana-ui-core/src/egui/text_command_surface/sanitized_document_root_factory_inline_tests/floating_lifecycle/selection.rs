const SELECTION_TEXT_HORIZONTAL_INSET: f32 = 8.0;
use super::*;

pub(super) fn select_initial_range(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    initial: &super::super::SanitizedDocumentRootFrame,
) {
    let text_frame = &initial.output.evidence_text.record.frame;
    let content_bounds = text_frame.content_bounds;
    assert!(content_bounds.width > 24);
    let start = egui::pos2(
        content_bounds.x as f32 + SELECTION_TEXT_HORIZONTAL_INSET,
        content_bounds.y as f32 + content_bounds.height as f32 / 2.0,
    );
    let midpoint = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 / 2.0,
        start.y,
    );
    let end = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 - SELECTION_TEXT_HORIZONTAL_INSET,
        start.y,
    );

    let _ = run_root_frame_events(context, root, vec![pointer_button(start, true)]);
    let (_, dragging) =
        run_root_frame_events(context, root, vec![egui::Event::PointerMoved(midpoint)]);
    let (_, _selected) = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(end)]);
    let (_, released) = run_root_frame_events(context, root, vec![pointer_button(end, false)]);
    let selection = &released.output.evidence_text.record.frame.selection.range;
    let ordered_selection = selection.ordered();
    assert!(ordered_selection.start < ordered_selection.end);
    assert!(
        dragging
            .output
            .evidence_text
            .events
            .iter()
            .any(|event| matches!(
                event,
                crate::text_surface::TextSurfaceEvent::SelectionChanged { .. }
            ))
    );
    assert!(
        released
            .output
            .floating
            .as_ref()
            .and_then(|value| value.record.as_ref())
            .is_some()
    );
}

pub(super) fn dismiss_then_collapse(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) -> super::super::SanitizedDocumentRootFrame {
    let escaped = run_root_frame_events(context, root, vec![key_press(egui::Key::Escape)]).1;
    assert!(
        escaped
            .output
            .floating
            .as_ref()
            .is_none_or(|value| value.record.is_none())
    );
    let escaped_next = run_root_frame_events(context, root, Vec::new()).1;
    assert!(
        escaped_next
            .output
            .evidence_text
            .record
            .frame
            .accessibility
            .root
            .focused
    );

    let collapsed = run_root_frame_events(context, root, vec![key_press(egui::Key::ArrowRight)]).1;
    let collapsed_selection = &collapsed.output.evidence_text.record.frame.selection.range;
    assert!(collapsed_selection.is_collapsed());
    assert!(
        collapsed
            .output
            .floating
            .as_ref()
            .is_none_or(|value| value.record.is_none())
    );

    collapsed
}

pub(super) fn select_again(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    collapsed: &super::super::SanitizedDocumentRootFrame,
) -> super::super::SanitizedDocumentRootFrame {
    let text_frame = &collapsed.output.evidence_text.record.frame;
    let content_bounds = text_frame.content_bounds;
    let start = egui::pos2(
        content_bounds.x as f32 + SELECTION_TEXT_HORIZONTAL_INSET,
        content_bounds.y as f32 + content_bounds.height as f32 / 2.0,
    );
    let midpoint = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 / 2.0,
        start.y,
    );
    let end = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 - SELECTION_TEXT_HORIZONTAL_INSET,
        start.y,
    );
    let _ = run_root_frame_events(context, root, vec![pointer_button(start, true)]);
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(midpoint)]);
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(end)]);
    let (_, reselected) = run_root_frame_events(context, root, vec![pointer_button(end, false)]);
    reselected
}
