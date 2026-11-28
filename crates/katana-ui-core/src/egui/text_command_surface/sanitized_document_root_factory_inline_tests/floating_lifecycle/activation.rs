use super::*;

pub(super) fn click_floating_action(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    reselected: &super::super::SanitizedDocumentRootFrame,
) -> super::super::SanitizedDocumentRootFrame {
    let floating_action = reselected
        .floating_action_rects()
        .first()
        .copied()
        .expect("floating action bounds are available only in the test frame");
    let floating_point = egui::pos2(
        floating_action.x as f32 + floating_action.width as f32 / 2.0,
        floating_action.y as f32 + floating_action.height as f32 / 2.0,
    );
    let _ = run_root_frame_events(
        context,
        root,
        vec![egui::Event::PointerMoved(floating_point)],
    );
    let _ = run_root_frame_events(context, root, vec![pointer_button(floating_point, true)]);
    run_root_frame_events(context, root, vec![pointer_button(floating_point, false)]).1
}

pub(super) fn assert_lifecycle_command_once(
    floating_clicked: &super::super::SanitizedDocumentRootFrame,
    floating_calls: &Rc<RefCell<usize>>,
    top_calls: &Rc<RefCell<usize>>,
) {
    let mut floating_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_command_forwarded_once(floating_clicked, floating_calls, &mut floating_forwarder);
    assert_eq!(*top_calls.borrow(), 0);
    assert_eq!(*floating_calls.borrow(), 1);
    let public_record_debug = format!("{:?}", floating_clicked.record());
    for forbidden in ["panel_bounds", "actions", "floating-target-secret"] {
        assert!(!public_record_debug.contains(forbidden));
    }
    for forbidden in [
        "floating-target-secret",
        "top-target-secret",
        "太字 日本語",
        "トップ 日本語",
        "選択操作 日本語",
    ] {
        assert!(!format!("{floating_clicked:?}").contains(forbidden));
        assert!(
            !floating_forwarder
                .transport_debug
                .as_deref()
                .expect("transport debug")
                .contains(forbidden)
        );
    }
}

pub(super) fn outside_both_regions(
    reselected: &super::super::SanitizedDocumentRootFrame,
) -> egui::Pos2 {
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
    assert!(
        (outside.x.round() as i32) < floating.panel_bounds.x
            || (outside.x.round() as i32)
                >= floating
                    .panel_bounds
                    .x
                    .saturating_add_unsigned(floating.panel_bounds.width)
    );
    assert!(
        (outside.y.round() as i32) < floating.panel_bounds.y
            || (outside.y.round() as i32)
                >= floating
                    .panel_bounds
                    .y
                    .saturating_add_unsigned(floating.panel_bounds.height)
    );

    outside
}

pub(super) fn dismiss_outside(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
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
