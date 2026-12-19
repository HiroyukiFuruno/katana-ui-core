use super::*;

impl KucOrderedHistoryPort for BoundaryHistoryPort {
    fn resolve(
        &mut self,
        _: KucOrderedHistoryRequest,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        Err(KucOrderedHistoryPortError::StaleRequest)
    }

    fn resolve_at_boundary(
        &mut self,
        request: KucOrderedHistoryRequest,
        preceding_events: &[TextSurfaceEvent],
        selection: Option<&KucUiSelectionSnapshot>,
    ) -> Result<Option<KucOrderedHistoryResponse>, KucOrderedHistoryPortError> {
        assert_eq!(request.delivery().event_index(), 1);
        self.deliveries.borrow_mut().push(BoundaryDelivery {
            operation: request.operation(),
            events: preceding_events.to_vec(),
            selection: selection
                .expect("editable selection at history boundary")
                .clone(),
        });
        Ok(self.response.take())
    }
}

#[test]
fn ordered_history_receives_the_same_input_edit_before_undo_or_redo() {
    for (operation, shift) in [
        (TextSurfaceHistoryOperation::Undo, false),
        (TextSurfaceHistoryOperation::Redo, true),
    ] {
        for prefix in ["b", "β"] {
            for discard in [false, true] {
                assert_ordered_history_input(operation, shift, prefix, discard);
            }
        }
    }
}

#[test]
fn pointer_selection_restore_survives_the_next_frame_without_input() {
    let context = egui::Context::default();
    let (mut root, events) = fixture("日本語⭐️abc", 0);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let start = egui::pos2(4.0, 12.0);
    let end = egui::pos2(160.0, 12.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame_with_events(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(start), button(start, true)],
    );
    frame_with_events(&context, &mut root, vec![egui::Event::PointerMoved(end)]);
    let selected = frame_with_events(&context, &mut root, vec![button(end, false)]);
    let saved = selected
        .ui_selection_after_input()
        .snapshot()
        .expect("pointer selection snapshot");
    assert_eq!(last_selection(&events), Some((0, "日本語⭐️abc".len())));

    let changed = frame(&context, &mut root, Some(egui::Key::Home));
    assert_ne!(changed.ui_selection_after_input().snapshot(), Some(saved));
    let request = saved.restore_request();
    root.restore_ui_selection_once(&request).expect("restore");
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(saved));

    let idle = frame(&context, &mut root, None);
    assert_eq!(idle.ui_selection_after_input().snapshot(), Some(saved));
    assert_eq!(
        root.restore_ui_selection_once(&request),
        Err(KucUiSelectionRestoreError::DuplicateRequest)
    );
}

pub(super) fn last_selection(events: &Events) -> Option<(usize, usize)> {
    events.borrow().iter().rev().find_map(|event| match event {
        TextSurfaceEvent::SelectionChanged {
            selection_start,
            selection_end,
        } => Some((*selection_start, *selection_end)),
        _ => None,
    })
}

#[test]
fn saved_short_line_caret_restores_desired_column_and_reuses_snapshot() {
    let context = egui::Context::default();
    let (mut root, events) = fixture("abcdef\nx\nabcdef", 6);
    for _ in 0..3 {
        frame(&context, &mut root, None);
    }
    let before = root.ui_selection_before_input();
    let short = frame(&context, &mut root, Some(egui::Key::ArrowDown));
    assert_eq!(last_selection(&events), Some((8, 8)));
    let saved = short
        .ui_selection_after_input()
        .snapshot()
        .expect("focused snapshot")
        .clone();
    assert_eq!(format!("{saved:?}"), "KucUiSelectionSnapshot(..)");
    assert_eq!(before.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(
        short.ui_selection_after_input().phase(),
        KucUiSelectionPhase::AfterInput
    );
    assert_eq!(
        before.frame_number(),
        short.ui_selection_after_input().frame_number()
    );
    let idle = frame(&context, &mut root, None);
    assert_eq!(Some(&saved), idle.ui_selection_after_input().snapshot());
    for _ in 0..2 {
        frame(&context, &mut root, Some(egui::Key::Home));
        let request = saved.restore_request();
        root.restore_ui_selection_once(&request).expect("restore");
        assert_eq!(
            root.restore_ui_selection_once(&request),
            Err(KucUiSelectionRestoreError::DuplicateRequest)
        );
        frame(&context, &mut root, Some(egui::Key::ArrowDown));
        assert_eq!(last_selection(&events), Some((15, 15)));
    }
}
