use super::*;

#[test]
fn search_dialog_ime_confirmation_does_not_submit_query_or_activate_results() {
    for label in ["mode1", "含める", "除外"] {
        for selected in [false, true] {
            for commit_first in [false, true] {
                let context = egui::Context::default();
                let mut root = root();
                let mut host = Host::default();
                let mut search = mode(1);
                search.results = vec![SearchResultRow {
                    target: target(6),
                    label: "旧結果".into(),
                    auxiliary_label: None,
                    snippet: None,
                    highlights: Vec::new(),
                    disabled: false,
                }];
                root.synchronize_selection_dialog(
                    SelectionDialogProjectionLease::new(
                        1,
                        "日本語検索",
                        controls(),
                        SelectionDialogProjection::Search(SearchResultProjection {
                            modes: vec![search, mode(2)],
                            active_mode: target(1),
                        }),
                    )
                    .expect("lease"),
                )
                .expect("attach");
                for _ in 0..3 {
                    frame(&context, &mut root, Vec::new(), &mut host);
                }
                if selected {
                    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
                }
                let (_, output) = frame(&context, &mut root, Vec::new(), &mut host);
                frame(
                    &context,
                    &mut root,
                    ax_focus_text_input(&output, label),
                    &mut host,
                );
                let before = host.operations.len();
                let mut preedit = vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "にほん".into(),
                    active_range_chars: None,
                })];
                preedit.extend(key(egui::Key::Enter));
                frame(&context, &mut root, preedit, &mut host);
                frame(&context, &mut root, key(egui::Key::Enter), &mut host);
                let commit = egui::Event::Ime(egui::ImeEvent::Commit("日本".into()));
                let mut confirmation = key(egui::Key::Enter);
                if commit_first {
                    confirmation.insert(0, commit);
                } else {
                    confirmation.push(commit);
                }
                let (_, committed) = frame(&context, &mut root, confirmation, &mut host);
                assert!(
                    host.operations[before..].iter().all(|operation| !matches!(
                        operation,
                        SelectionDialogOperation::SearchRequested { .. }
                            | SelectionDialogOperation::ResultSelected { .. }
                    )),
                    "{label}, selected={selected}, commit_first={commit_first}"
                );
                assert!(
                    committed
                        .platform_output
                        .accesskit_update
                        .as_ref()
                        .expect("AX")
                        .nodes
                        .iter()
                        .any(|(_, node)| node.label() == Some(label)
                            && node.value().is_some_and(|value| value.contains("日本"))),
                    "the focused input must accept the committed text: {label}"
                );
                let after_commit = host.operations.len();
                frame(&context, &mut root, key(egui::Key::Enter), &mut host);
                assert_eq!(
                    &host.operations[after_commit..],
                    &[SelectionDialogOperation::SearchRequested { mode: target(1) }],
                    "ordinary Enter must resume after composition: {label}"
                );
                let (_, composing) = frame(
                    &context,
                    &mut root,
                    vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                        text: "途中".into(),
                        active_range_chars: None,
                    })],
                    &mut host,
                );
                frame(
                    &context,
                    &mut root,
                    ax_activate(&composing, "mode2"),
                    &mut host,
                );
                let (_, switched) = frame(&context, &mut root, Vec::new(), &mut host);
                frame(
                    &context,
                    &mut root,
                    ax_focus_text_input(&switched, "mode2"),
                    &mut host,
                );
                let after_switch = host.operations.len();
                frame(&context, &mut root, key(egui::Key::Enter), &mut host);
                assert_eq!(
                    &host.operations[after_switch..],
                    &[SelectionDialogOperation::SearchRequested { mode: target(2) }],
                    "an inactive mode's composition must not block the focused input"
                );
            }
        }
    }
}
