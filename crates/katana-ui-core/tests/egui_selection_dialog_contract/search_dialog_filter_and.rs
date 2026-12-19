use super::*;

#[test]
fn search_dialog_filter_and_option_changes_clear_keyboard_result_before_enter() {
    let run = |changed: &str, change: fn(&SelectionDialogOperation) -> bool| {
        let context = egui::Context::default();
        let mut root = root();
        let mut host = Host::default();
        let mut search = mode(1);
        search.searched = true;
        search.options = vec![
            katana_ui_core::egui::text_command_surface::SearchResultOption {
                target: target(3),
                label: "オプション".into(),
                enabled: true,
                selected: false,
            },
        ];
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
                "条件変更",
                controls(),
                SelectionDialogProjection::Search(SearchResultProjection {
                    modes: vec![search],
                    active_mode: target(1),
                }),
            )
            .expect("lease"),
        )
        .expect("attach");
        for _ in 0..3 {
            frame(&context, &mut root, Vec::new(), &mut host);
        }
        frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
        let (_, output) = frame(&context, &mut root, Vec::new(), &mut host);
        let events = if changed == "オプション" {
            ax_click(&output, changed)
        } else {
            ax_focus_text_input(&output, changed)
        };
        frame(&context, &mut root, events, &mut host);
        if changed != "オプション" {
            frame(
                &context,
                &mut root,
                vec![egui::Event::Text("条件".into())],
                &mut host,
            );
        }
        let (_, after_change) = frame(&context, &mut root, Vec::new(), &mut host);
        frame(
            &context,
            &mut root,
            ax_focus_text_input(&after_change, "mode1"),
            &mut host,
        );
        let before_enter = host.operations.len();
        frame(&context, &mut root, key(egui::Key::Enter), &mut host);
        assert_eq!(
            &host.operations[before_enter..],
            &[SelectionDialogOperation::SearchRequested { mode: target(1) }],
            "{changed} must search rather than activate the stale result"
        );
        assert!(host.operations.iter().any(change), "{changed}");
        assert!(!host.operations.iter().any(|operation| {
            matches!(
                operation,
                SelectionDialogOperation::ResultSelected {
                    target: selected_target,
                    ..
                } if *selected_target == target(6)
            )
        }));
    };

    run("含める", |operation| {
        matches!(operation, SelectionDialogOperation::IncludeChanged { .. })
    });
    run("除外", |operation| {
        matches!(operation, SelectionDialogOperation::ExcludeChanged { .. })
    });
    run("オプション", |operation| {
        matches!(operation, SelectionDialogOperation::OptionChanged { .. })
    });
}
