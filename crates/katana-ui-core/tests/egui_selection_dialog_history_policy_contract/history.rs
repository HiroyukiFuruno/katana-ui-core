use super::*;

#[test]
fn history_and_text_input_in_one_frame_follow_original_order() {
    let press = |key, repeat| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: egui::Modifiers::NONE,
    };
    for (input, expected) in [
        (
            vec![
                press(egui::Key::ArrowUp, false),
                egui::Event::Text("x".into()),
            ],
            vec!["h:最新", "q:最新x"],
        ),
        (
            vec![
                egui::Event::Text("x".into()),
                press(egui::Key::ArrowUp, false),
            ],
            vec!["q:元x", "h:最新"],
        ),
        (
            vec![
                press(egui::Key::ArrowUp, false),
                egui::Event::Text("x".into()),
                press(egui::Key::ArrowDown, false),
            ],
            vec!["h:最新", "q:最新x"],
        ),
        (
            vec![
                press(egui::Key::ArrowUp, false),
                press(egui::Key::ArrowUp, true),
                egui::Event::Text("x".into()),
            ],
            vec!["h:最新", "h:最古", "q:最古x"],
        ),
        (
            vec![
                press(egui::Key::ArrowUp, false),
                press(egui::Key::ArrowLeft, false),
                egui::Event::Text("x".into()),
            ],
            vec!["h:最新", "q:最x新"],
        ),
    ] {
        let context = egui::Context::default();
        let mut root = root();
        let mut host = Host::default();
        root.synchronize_selection_dialog(lease(1, projection("元")))
            .unwrap();
        for _ in 0..3 {
            frame(&context, &mut root, vec![], &mut host);
        }
        frame(&context, &mut root, input, &mut host);
        let actual = host
            .operations
            .iter()
            .map(|operation| match operation {
                SelectionDialogOperation::QueryHistoryNavigated { value, .. } => {
                    format!("h:{value}")
                }
                SelectionDialogOperation::QueryChanged { value, .. } => format!("q:{value}"),
                other => panic!("unexpected operation: {other:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
}

#[test]
fn explicit_history_selection_resets_traversal_and_becomes_next_draft() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("下書き⭐️")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    let (clicked, _) = frame(&context, &mut root, ax_click(&output, "最古"), &mut host);
    assert!(clicked.forward_events_once(&mut host).is_err());
    assert_eq!(
        host.operations,
        vec![
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(3)),
                value: "最新".into(),
                direction: SearchQueryHistoryDirection::Older
            },
            SelectionDialogOperation::HistorySelected {
                mode: target(1),
                target: target(4)
            },
        ]
    );
    root.synchronize_selection_dialog(lease(2, projection("最古")))
        .unwrap();
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    frame(
        &context,
        &mut root,
        ax_focus_text_input(&output, "mode1"),
        &mut host,
    );
    let (_, focused) = frame(&context, &mut root, vec![], &mut host);
    let ax = focused
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX");
    assert!(ax.nodes.iter().any(|(id, node)| *id == ax.focus
        && node.label() == Some("mode1")
        && node.value() == Some("最古")));
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(
        &host.operations[before..],
        &[
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: Some(target(3)),
                value: "最新".into(),
                direction: SearchQueryHistoryDirection::Older
            },
            SelectionDialogOperation::QueryHistoryNavigated {
                mode: target(1),
                target: None,
                value: "最古".into(),
                direction: SearchQueryHistoryDirection::Newer
            },
        ]
    );
    let (_, output) = frame(&context, &mut root, vec![], &mut host);
    let ax = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX");
    assert!(ax.nodes.iter().any(|(id, node)| *id == ax.focus
        && node.label() == Some("mode1")
        && node.value() == Some("最古")));
}
