use super::*;

#[test]
fn disabled_history_is_skipped_and_changed_membership_resets_cursor() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let mut p = projection("元");
    if let SelectionDialogProjection::Search(search) = &mut p {
        search.modes[0].history[0].disabled = true;
    }
    root.synchronize_selection_dialog(lease(1, p.clone()))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    assert!(
        matches!(host.operations.last(), Some(SelectionDialogOperation::QueryHistoryNavigated { target: Some(id), .. }) if id == &target(4))
    );
    if let SelectionDialogProjection::Search(search) = &mut p {
        search.modes[0].query = "最古".into();
        search.modes[0].history[0].disabled = false;
    }
    root.synchronize_selection_dialog(lease(2, p)).unwrap();
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
}

#[test]
fn readonly_and_disabled_queries_do_not_navigate_history() {
    for disabled in [false, true] {
        let context = egui::Context::default();
        let mut root = root();
        let mut host = Host::default();
        let policy = lease(1, projection("元"))
            .disabled(disabled)
            .readonly(!disabled);
        root.synchronize_selection_dialog(policy).unwrap();
        for _ in 0..3 {
            frame(&context, &mut root, vec![], &mut host);
        }
        frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
        assert!(host.operations.iter().all(|event| !matches!(
            event,
            SelectionDialogOperation::QueryHistoryNavigated { .. }
        )));
    }
}

#[test]
fn same_frame_arrow_presses_and_repeats_follow_input_order() {
    for (keys, expected) in [
        (
            vec![(egui::Key::ArrowUp, false), (egui::Key::ArrowUp, false)],
            vec!["最新", "最古"],
        ),
        (
            vec![(egui::Key::ArrowUp, false), (egui::Key::ArrowDown, false)],
            vec!["最新", "下書き⭐️"],
        ),
        (
            vec![(egui::Key::ArrowDown, false), (egui::Key::ArrowUp, false)],
            vec!["最新"],
        ),
        (
            vec![(egui::Key::ArrowUp, false), (egui::Key::ArrowUp, true)],
            vec!["最新", "最古"],
        ),
    ] {
        let context = egui::Context::default();
        let mut root = root();
        let mut host = Host::default();
        root.synchronize_selection_dialog(lease(1, projection("下書き⭐️")))
            .unwrap();
        for _ in 0..3 {
            frame(&context, &mut root, vec![], &mut host);
        }
        let input = keys
            .into_iter()
            .map(|(key, repeat)| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat,
                modifiers: egui::Modifiers::NONE,
            })
            .collect();
        let (result, _) = frame(&context, &mut root, input, &mut host);
        assert!(result.forward_events_once(&mut host).is_err());
        context.input(|state| {
            assert!(!state.events.iter().any(|event| matches!(event,
                egui::Event::Key { key: egui::Key::ArrowUp | egui::Key::ArrowDown, pressed: true, modifiers, .. }
                    if *modifiers == egui::Modifiers::NONE)));
        });
        let actual = host
            .operations
            .iter()
            .map(|operation| match operation {
                SelectionDialogOperation::QueryHistoryNavigated { value, .. } => value.as_str(),
                other => panic!("unexpected operation: {other:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
}

#[test]
fn modified_arrow_and_other_keys_are_not_consumed_by_history() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("元")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let modified = egui::Event::Key {
        key: egui::Key::ArrowUp,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::SHIFT,
    };
    let other = egui::Event::Key {
        key: egui::Key::F2,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    frame(
        &context,
        &mut root,
        vec![modified.clone(), other.clone()],
        &mut host,
    );
    assert!(
        host.operations
            .iter()
            .all(|op| !matches!(op, SelectionDialogOperation::QueryHistoryNavigated { .. }))
    );
    context.input(|input| {
        assert!(input.events.contains(&modified));
        assert!(input.events.contains(&other));
    });
}
