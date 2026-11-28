use super::*;

#[test]
fn selected_options_project_the_opaque_selected_row() {
    let options = EguiFileTreeOptions::new(vec![
        FileTreeItem::new("readme", "README.md"),
        FileTreeItem::new("license", "LICENSE"),
    ])
    .selected("license");
    let snapshot = FileTreeSnapshot::from_options(&options, &FileTreeState::default());

    assert_eq!("license", options.selected_id);
    assert_eq!(
        Some("license"),
        snapshot
            .indexed_row("license")
            .map(|(_, row)| row.id.as_str())
    );
    assert!(snapshot.indexed_row("removed-row").is_none());
}

#[test]
fn keyboard_anchor_keeps_caret_and_viewport_geometry() {
    let context = egui::Context::default();
    let mut observed = None;

    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(640.0, 320.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                observed = Some(keyboard_anchor(
                    egui::Rect::from_min_size(egui::pos2(11.2, 17.8), egui::vec2(240.0, 24.0)),
                    ui,
                ));
            });
        },
    );

    let anchor = observed.expect("keyboard anchor is created in an egui frame");
    assert_eq!(UiTextSelectionRange::caret(0), anchor.selection());
    assert!(anchor.viewport_bounds().width >= 640);
    assert!(anchor.viewport_bounds().height >= 320);
}
