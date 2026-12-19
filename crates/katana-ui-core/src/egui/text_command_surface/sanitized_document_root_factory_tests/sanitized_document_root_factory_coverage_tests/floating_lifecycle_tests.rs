fn coverage_select_initial_range(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    initial: &super::SanitizedDocumentRootFrame,
) {
    let text_frame = &initial.output.evidence_text.record.frame;
    let content_bounds = text_frame.content_bounds;
    assert!(content_bounds.width > 24);
    let start = egui::pos2(
        content_bounds.x as f32 + FLOATING_SURFACE_HORIZONTAL_OFFSET,
        content_bounds.y as f32 + content_bounds.height as f32 / 2.0,
    );
    let midpoint = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 / 2.0,
        start.y,
    );
    let end = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 - FLOATING_SURFACE_HORIZONTAL_OFFSET,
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

fn coverage_dismiss_then_collapse(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
) -> super::SanitizedDocumentRootFrame {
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

fn coverage_outside_both_regions(reselected: &super::SanitizedDocumentRootFrame) -> egui::Pos2 {
    let floating = reselected
        .output
        .floating
        .as_ref()
        .and_then(|value| value.record.as_ref())
        .expect("reselection opens floating surface");
    let text_bounds = reselected.output.evidence_text.record.frame.content_bounds;
    let outside = egui::pos2(
        text_bounds.x.saturating_sub(1) as f32,
        text_bounds.y.saturating_sub(1) as f32,
    );
    assert!((outside.x.round() as i32) < text_bounds.x);
    assert!((outside.y.round() as i32) < text_bounds.y);
    assert!((outside.x.round() as i32) < floating.panel_bounds.x);
    assert!((outside.y.round() as i32) < floating.panel_bounds.y);

    outside
}

fn coverage_dismiss_outside(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    outside: egui::Pos2,
) {
    let outside_dismissed =
        run_root_frame_events(context, root, vec![pointer_button(outside, true)]).1;
    assert!(
        outside_dismissed
            .output
            .floating
            .as_ref()
            .is_none_or(|value| value.record.is_none())
    );
    let outside_dismissed_next = run_root_frame_events(context, root, Vec::new()).1;
    assert!(
        outside_dismissed_next
            .output
            .evidence_text
            .record
            .frame
            .accessibility
            .root
            .focused
    );
}

#[path = "floating_lifecycle_tests/coverage_lifecycle_floating.rs"]
mod coverage_lifecycle_floating;
