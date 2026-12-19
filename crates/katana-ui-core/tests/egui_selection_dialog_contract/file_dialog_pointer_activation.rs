use super::*;

#[test]
fn file_dialog_pointer_activation_select_button_and_reverse_navigation_are_real() {
    let context = egui::Context::default();
    let mut dialog_root = root();
    let mut host = Host::default();
    let items = vec![
        FileSelectionItem {
            target: target(1),
            label: "資料フォルダ".into(),
            depth: 0,
            navigable: true,
            selectable: false,
            disabled: false,
        },
        FileSelectionItem {
            target: target(2),
            label: "文書.txt".into(),
            depth: 0,
            navigable: false,
            selectable: true,
            disabled: false,
        },
    ];
    let projection = || {
        SelectionDialogProjection::File(FileSelectionProjection {
            items: items.clone(),
            failure: None,
        })
    };
    dialog_root
        .synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(1, "ファイル", controls(), projection())
                .expect("lease"),
        )
        .expect("attach");
    for _ in 0..3 {
        frame(&context, &mut dialog_root, Vec::new(), &mut host);
    }
    let (_, initial) = frame(&context, &mut dialog_root, Vec::new(), &mut host);
    let (_, after_folder) = frame(
        &context,
        &mut dialog_root,
        ax_activate(&initial, "資料フォルダ"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::Navigated { target: target(1) })
    );
    frame(
        &context,
        &mut dialog_root,
        key(egui::Key::ArrowUp),
        &mut host,
    );
    let (_, _after_file) = frame(
        &context,
        &mut dialog_root,
        ax_activate(&after_folder, "文書.txt"),
        &mut host,
    );
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::FileSelected { target: target(2) })
    );

    let mut select_root = root();
    let mut select_host = Host::default();
    select_root
        .synchronize_selection_dialog(
            SelectionDialogProjectionLease::new(1, "選択", controls(), projection())
                .expect("select lease"),
        )
        .expect("select attach");
    let (_, initial) = frame(&context, &mut select_root, Vec::new(), &mut select_host);
    let _ = frame(
        &context,
        &mut select_root,
        key(egui::Key::ArrowDown),
        &mut select_host,
    );
    let (_, selected) = frame(
        &context,
        &mut select_root,
        key(egui::Key::ArrowDown),
        &mut select_host,
    );
    let (_, _closed) = frame(
        &context,
        &mut select_root,
        ax_activate(&selected, "選択"),
        &mut select_host,
    );
    assert!(
        select_host
            .operations
            .contains(&SelectionDialogOperation::FileSelected { target: target(2) })
    );
    assert!(
        initial
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("選択")))
    );
}
