use super::*;

pub(super) fn grouped(id: &str, label: &str, diagnostic: &str) -> DiagnosticItem {
    DiagnosticItem::new(
        diagnostic,
        DiagnosticSeverity::Error,
        format!("診断 {diagnostic}"),
        DiagnosticLocation::new(label, 1, 1).file_group_key(id),
    )
}

#[test]
fn public_root_keeps_group_keys_opaque_and_labels_visible_in_accesskit() {
    let first = grouped("opaque-a", "同じ表示名", "a");
    let second = grouped("opaque-b", "同じ表示名", "b");
    let diagnostics =
        diagnostics([first, second]).option(katana_ui_core::molecule::DiagnosticsListOptions {
            group_by: katana_ui_core::molecule::DiagnosticsGroupBy::Location,
            ..Default::default()
        });
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = root(diagnostics);
    let mut output = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            output = Some(root.show(ui).expect("root frame"));
        },
    );
    full.textures_delta.clear();
    let ax = full
        .platform_output
        .accesskit_update
        .expect("AccessKit update");
    let groups = ax
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == egui::accesskit::Role::Button
                && node
                    .label()
                    .is_some_and(|label| label.starts_with("− 同じ表示名"))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        groups.len(),
        2,
        "both opaque groups must render independently"
    );
    assert!(output.is_some());
    assert!(
        ax.nodes
            .iter()
            .filter_map(|(_, n)| n.label())
            .all(|label| !label.contains("opaque-"))
    );
    assert!(
        ax.nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 a"))
    );
    assert!(
        ax.nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Error: 診断 b"))
    );
}

#[test]
fn opaque_keys_do_not_collide_with_unkeyed_display_names() {
    let list = diagnostics([grouped("b", "a", "first"), item("second", "b", 1)]).option(
        katana_ui_core::molecule::DiagnosticsListOptions {
            group_by: katana_ui_core::molecule::DiagnosticsGroupBy::Location,
            ..Default::default()
        },
    );
    assert_eq!(list.render_snapshot().visible.groups.len(), 2);
}
