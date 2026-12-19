use super::*;

#[test]
fn actual_accesskit_tree_exposes_surface_text_gutter_and_context() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let _ = surface.apply_action(TextSurfaceAction::TextArea(
        katana_ui_core::atom::TextAreaAction::Select(katana_ui_core::atom::TextAreaSelection {
            start: 0,
            end: "日本語 ⭐️".len(),
        }),
    ));
    let mut render_result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();

    assert!(render_result.is_some());
    let Some(render_result) = render_result else {
        return;
    };
    assert!(render_result.is_ok());
    let Ok(rendered) = render_result else {
        return;
    };
    let expected_surface_bounds = rendered.record.frame.surface_bounds;
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    let root = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::MultilineTextInput);
    assert!(root.is_some());
    let Some(root) = root else {
        return;
    };
    assert_eq!(Some("編集領域"), root.label());
    assert_eq!(Some("日本語 ⭐️"), root.value());
    let Some(bounds) = root.bounds() else {
        panic!("the text surface root did not expose surface bounds");
    };
    assert_eq!(f64::from(expected_surface_bounds.x), bounds.x0);
    assert_eq!(f64::from(expected_surface_bounds.y), bounds.y0);
    assert_eq!(
        f64::from(
            expected_surface_bounds
                .x
                .saturating_add_unsigned(expected_surface_bounds.width)
        ),
        bounds.x1
    );
    assert_eq!(
        f64::from(
            expected_surface_bounds
                .y
                .saturating_add_unsigned(expected_surface_bounds.height)
        ),
        bounds.y1
    );
    let Some(selection) = root.text_selection() else {
        panic!("the text surface root did not expose its selection");
    };
    assert_eq!(0, selection.anchor.character_index);
    assert_eq!(6, selection.focus.character_index);
    assert!(root.supports_action(egui::accesskit::Action::SetTextSelection));
    let text_run = update.nodes.iter().find(|(_, node)| {
        node.role() == egui::accesskit::Role::TextRun && node.value() == Some("日本語 ⭐️")
    });
    assert!(text_run.is_some());
    let Some((text_run_id, _)) = text_run else {
        return;
    };
    let accessibility_container = update.nodes.iter().find(|(node_id, node)| {
        root.children().contains(node_id) && node.role() == egui::accesskit::Role::GenericContainer
    });
    assert!(accessibility_container.is_some());
    let Some((_, accessibility_container)) = accessibility_container else {
        return;
    };
    assert!(accessibility_container.children().contains(text_run_id));
    let button_labels = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::Button)
        .filter_map(|(_, node)| node.label())
        .collect::<Vec<_>>();
    assert!(button_labels.contains(&"1 行目"));
    assert!(button_labels.contains(&"選択範囲のコンテキスト"));
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button
            && node.label() == Some("1 行目")
            && node.description() == Some("現在行")
    }));
}
