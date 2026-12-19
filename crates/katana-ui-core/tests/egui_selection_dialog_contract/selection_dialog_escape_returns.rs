use super::*;

#[test]
fn selection_dialog_escape_returns_text_input_to_the_host() {
    let context = egui::Context::default();
    let mut root = focused_root();
    let mut host = Host::default();
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    let (before, _) = frame(
        &context,
        &mut root,
        vec![egui::Event::Text("事前".into())],
        &mut host,
    );
    assert!(
        before.ui_selection_after_input().snapshot().is_some(),
        "body must be focused before opening modal"
    );
    assert!(host.text_changes.iter().any(|value| value.contains("事前")));
    let original_focus = context
        .memory(|memory| memory.focused())
        .expect("original body focus");
    host.text_changes.clear();
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "検索",
            controls(),
            SelectionDialogProjection::Search(SearchResultProjection {
                modes: vec![mode(1)],
                active_mode: target(1),
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("検索入力".into())],
        &mut host,
    );
    assert!(
        host.text_changes.is_empty(),
        "modal must own input while open"
    );
    frame(&context, &mut root, key(egui::Key::Escape), &mut host);
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(original_focus),
        "close restores original focus ID"
    );
    assert_eq!(
        host.operations.last(),
        Some(&SelectionDialogOperation::Closed)
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Text("本文入力".into())],
        &mut host,
    );
    let (after, _) = frame(&context, &mut root, Vec::new(), &mut host);
    assert!(
        host.text_changes
            .iter()
            .any(|value| value.contains("本文入力")),
        "text changes: {:?}, body availability {:?}",
        host.text_changes,
        after.ui_selection_after_input().availability()
    );
    let delivered = host.text_changes.len();
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new(), &mut host);
    }
    assert_eq!(
        host.text_changes.len(),
        delivered,
        "deferred input is consumed once"
    );
    assert_eq!(
        host.text_changes
            .last()
            .unwrap()
            .matches("本文入力")
            .count(),
        1
    );
}
