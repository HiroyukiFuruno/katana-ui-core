use super::*;

fn frame(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot) -> egui::FullOutput {
    let mut output = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                output = Some(root.show(ui).expect("root frame"));
            });
        },
    );
    full.textures_delta.clear();
    assert!(output.is_some(), "public root must produce one frame");
    full
}

#[test]
fn public_root_lease_update_removes_deleted_diagnostic_from_render_and_accesskit() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = root(diagnostics([
        item("keep", "src/lib.rs", 3),
        item("remove", "src/lib.rs", 4),
    ]));
    let initial = frame(&context, &mut root);
    let initial_update = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("initial AccessKit");
    assert!(
        initial_update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 remove"))
    );

    root.synchronize_with_lease(lease(2, diagnostics([item("keep", "src/lib.rs", 3)])))
        .expect("updated diagnostics lease");
    let updated = frame(&context, &mut root);
    let update = updated
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("updated AccessKit");
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 keep"))
    );
    assert!(
        !update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 remove"))
    );
}

#[test]
fn public_root_diagnostics_lease_does_not_leak_removed_scope_state() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = diagnostics([item("all", "src/lib.rs", 3)]).scope("all", "全件", "全件の診断");
    let mut root = root(initial);
    let _ = frame(&context, &mut root);
    root.synchronize_with_lease(lease(2, diagnostics([item("other", "src/lib.rs", 8)])))
        .expect("lease without old scope");
    let update = frame(&context, &mut root)
        .platform_output
        .accesskit_update
        .expect("AccessKit");
    assert!(
        !update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("全件の診断"))
    );
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 other"))
    );
}

#[test]
fn public_root_scope_controls_publish_selected_and_toggled_accesskit_state() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let diagnostics = diagnostics([
        item("all", "src/all.rs", 1).scope("all"),
        item("current", "src/current.rs", 2).scope("current"),
    ])
    .scope("all", "全件", "全件の診断")
    .scope("current", "現在", "現在の診断");
    let mut root = root(diagnostics);
    let initial = frame(&context, &mut root);
    let ax = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit");
    let all = ax
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("全件の診断")).then_some(node))
        .expect("all scope");
    assert_eq!(all.role(), egui::accesskit::Role::RadioButton);
    assert_eq!(all.is_selected(), Some(true));
    assert_eq!(all.toggled(), Some(egui::accesskit::Toggled::True));
    let current = ax
        .nodes
        .iter()
        .find_map(|(_, node)| (node.label() == Some("現在の診断")).then_some(node))
        .expect("current scope");
    assert_eq!(current.is_selected(), Some(false));
    assert_eq!(current.toggled(), Some(egui::accesskit::Toggled::False));
}
