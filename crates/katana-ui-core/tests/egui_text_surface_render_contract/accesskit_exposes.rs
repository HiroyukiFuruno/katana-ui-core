use super::*;

#[test]
fn empty_single_line_surface_rasterizes_japanese_emoji_placeholder_and_exposes_it_to_accesskit() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("検索語")
                .placeholder("検索語 ⭐️")
                .min_rows(1)
                .max_rows(1)
                .auto_grow(false),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
        )
        .accessibility_label("検索語"),
    );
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

    let rendered = render_result
        .expect("the single-line placeholder surface did not produce a result")
        .expect("the single-line placeholder surface did not render");
    assert!(
        rendered
            .record
            .placeholder_raster_identity
            .as_deref()
            .is_some_and(|identity| identity.contains("検索語 ⭐️"))
    );
    assert!(rendered.record.placeholder_texture_bounds.is_some());
    assert!(
        rendered
            .record
            .layers
            .contains(&EguiTextSurfaceDrawLayer::PlaceholderTexture)
    );
    assert!(full_output.textures_delta.set.len() >= 2);
    full_output.textures_delta.clear();
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    let root = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::TextInput);
    let Some(root) = root else {
        panic!("the single-line placeholder surface did not expose a text input");
    };
    assert_eq!(Some("検索語 ⭐️"), root.placeholder());
}

#[test]
fn actual_accesskit_tree_exposes_disabled_root_and_gutter_reasons() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一\n二";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("disabled-editor").value(text).disabled(true),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .accessibility_label("編集領域")
        .disabled_reason("読み込み中")
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(
                    TextSurfaceGutterRow::new(0, "1")
                        .accessibility_label("1 行目")
                        .accessibility_description("明示的な説明"),
                )
                .row(TextSurfaceGutterRow::new(1, "2").accessibility_label("2 行目")),
        ),
    );
    let mut render_result = None;
    let mut full_output = context.run_ui(egui::RawInput::default(), |ui| {
        render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
    });
    assert!(render_result.is_some_and(|result| result.is_ok()));
    full_output.textures_delta.clear();
    let update = full_output
        .platform_output
        .accesskit_update
        .expect("the disabled surface did not emit an AccessKit update");

    let root = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::MultilineTextInput)
        .expect("the disabled surface did not expose its root node");
    assert!(root.is_disabled());
    assert_eq!(Some("読み込み中"), root.description());

    let first_row = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::Button && node.label() == Some("1 行目"))
        .expect("the first gutter row was not exposed");
    assert!(first_row.is_disabled());
    assert_eq!(Some("明示的な説明"), first_row.description());

    let second_row = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.role() == egui::accesskit::Role::Button && node.label() == Some("2 行目"))
        .expect("the second gutter row was not exposed");
    assert!(second_row.is_disabled());
    assert_eq!(Some("読み込み中"), second_row.description());
}
