use super::*;

pub(super) fn frame_width(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    host: &mut Host,
    width: f32,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    context.enable_accesskit();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 640.0),
            )),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui).expect("show")),
    );
    output.textures_delta.clear();
    let result = result.expect("frame");
    result.forward_events_once(host).expect("forward");
    (result, output)
}

#[test]
fn full_root_file_dialog_navigates_selects_and_forwards_once() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let files = |item| {
        SelectionDialogProjection::File(FileSelectionProjection {
            items: vec![item],
            failure: None,
        })
    };
    let folder = FileSelectionItem {
        target: target(1),
        label: "資料⭐️".into(),
        depth: 0,
        navigable: true,
        selectable: false,
        disabled: false,
    };
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(1, "ファイル選択", controls(), files(folder))
            .expect("lease"),
    )
    .expect("attach");
    frame(&context, &mut root, Vec::new(), &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    let (navigated, _) = frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        host.operations,
        vec![SelectionDialogOperation::Navigated { target: target(1) }]
    );
    assert!(navigated.forward_events_once(&mut host).is_err());
    let item = FileSelectionItem {
        target: target(2),
        label: "日本語.txt".into(),
        depth: 0,
        navigable: false,
        selectable: true,
        disabled: false,
    };
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(2, "ファイル選択", controls(), files(item))
            .expect("lease"),
    )
    .expect("attach");
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    frame(&context, &mut root, key(egui::Key::Enter), &mut host);
    assert_eq!(
        host.operations.last(),
        Some(&SelectionDialogOperation::FileSelected { target: target(2) })
    );
    let count = host.operations.len();
    frame(&context, &mut root, Vec::new(), &mut host);
    assert_eq!(host.operations.len(), count);
    assert!(host.text_changes.is_empty());
}

#[test]
fn selection_dialog_narrow_root_keeps_controls_in_bounds_and_reaches_last_file() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    let items = (0..40)
        .map(|value| FileSelectionItem {
            target: target(value),
            label: format!("末尾項目 {value} 日本語"),
            depth: 0,
            navigable: false,
            selectable: true,
            disabled: false,
        })
        .collect();
    root.synchronize_selection_dialog(
        SelectionDialogProjectionLease::new(
            1,
            "狭幅ファイル選択",
            controls(),
            SelectionDialogProjection::File(FileSelectionProjection {
                items,
                failure: None,
            }),
        )
        .expect("lease"),
    )
    .expect("attach");
    let (_, output) = frame_width(&context, &mut root, Vec::new(), &mut host, 320.0);
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("narrow file dialog AccessKit update");
    for (_, node) in &update.nodes {
        if let Some(bounds) = node.bounds() {
            assert!(
                bounds.x0 >= 0.0 && bounds.x1 <= 320.0,
                "node bounds overflow"
            );
        }
    }
    for _ in 0..40 {
        frame_width(
            &context,
            &mut root,
            key(egui::Key::ArrowDown),
            &mut host,
            320.0,
        );
    }
    let (_, idle_output) = frame_width(&context, &mut root, Vec::new(), &mut host, 320.0);
    let update = idle_output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("idle AccessKit update after keyboard scroll");
    let last = update
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("末尾項目 39 日本語")).then_some(node))
        .expect("last file remains in the viewport after scroll");
    let bounds = last.bounds().expect("last file bounds");
    assert!(bounds.y0 >= 0.0 && bounds.y1 <= 640.0);
    frame_width(&context, &mut root, key(egui::Key::Enter), &mut host, 320.0);
    assert!(
        host.operations
            .contains(&SelectionDialogOperation::FileSelected { target: target(39) })
    );
}
