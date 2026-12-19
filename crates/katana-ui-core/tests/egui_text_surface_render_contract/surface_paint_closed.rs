use super::*;

#[test]
fn missing_font_catalog_fails_closed_before_surface_paint() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig {
        proportional_candidates: Vec::new(),
        monospace_candidates: Vec::new(),
        emoji_candidates: Vec::new(),
        emoji_candidate_sha256: Vec::new(),
        cache_capacity: 1,
    });
    let mut surface = surface();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
    });
    output.textures_delta.clear();
    assert!(result.is_some_and(|value| value.is_err()));
}

#[test]
fn empty_gutter_label_fails_closed_while_building_the_real_paint_plan() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "paint failure";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("empty-gutter-label").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .gutter(TextSurfaceGutter::new(GUTTER_WIDTH).row(TextSurfaceGutterRow::new(0, ""))),
    );

    assert!(matches!(
        run_frame(&context, &mut adapter, &mut surface, Vec::new()),
        Err(EguiTextSurfaceError::Raster(
            PlatformTextRasterError::EmptyText
        ))
    ));
}

#[test]
fn trailing_empty_lines_keep_scroll_extent_without_stretching_text_texture() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut content_heights = Vec::new();
    let mut texture_heights = Vec::new();

    for (index, value) in ["a", "a\n", "a\n\n"].into_iter().enumerate() {
        let mut surface = surface_with_text_area(
            TextArea::new(format!("trailing-empty-{index}")).value(value),
            value,
        );
        let rendered = run_frame(&context, &mut adapter, &mut surface, Vec::new())
            .expect("trailing-empty-line surface should render");
        let text_texture = rendered
            .artifact
            .paint_plan
            .operations
            .iter()
            .find_map(|operation| match (&operation.layer, &operation.kind) {
                (
                    EguiTextSurfaceDrawLayer::TextTexture,
                    TextSurfacePaintOperationKind::Texture { bounds, texture },
                ) => Some((*bounds, texture.width, texture.height)),
                _ => None,
            })
            .expect("text texture operation");
        assert_eq!(rendered.record.texture_bounds, text_texture.0);
        assert_eq!(text_texture.1, rendered.record.texture_bounds.width);
        assert_eq!(text_texture.2, rendered.record.texture_bounds.height);
        assert!(rendered.record.frame.selection.caret.height > 0);
        assert!(
            rendered.record.frame.content_bounds.height >= rendered.record.texture_bounds.height
        );
        content_heights.push(rendered.record.frame.content_bounds.height);
        texture_heights.push(rendered.record.texture_bounds.height);
    }

    assert!(content_heights[1] > content_heights[0]);
    assert!(content_heights[2] > content_heights[1]);
    assert_eq!(texture_heights[0], texture_heights[1]);
    assert!(texture_heights[2] > texture_heights[1]);
    assert!(content_heights[1] > texture_heights[1]);
    assert!(content_heights[2] > texture_heights[2]);
}

#[test]
fn actual_egui_reuses_the_same_immutable_paint_plan_for_an_unchanged_surface() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();

    let first = run_frame(&context, &mut adapter, &mut surface, Vec::new())
        .expect("the initial text surface frame did not render");
    let second = run_frame(&context, &mut adapter, &mut surface, Vec::new())
        .expect("the repeated text surface frame did not render");

    assert_eq!(first.record, second.record);
    assert_eq!(
        first.artifact.frame_record_hash,
        second.artifact.frame_record_hash
    );
    assert_eq!(
        first.artifact.paint_plan_hash,
        second.artifact.paint_plan_hash
    );
    assert_eq!(first.artifact.paint_plan, second.artifact.paint_plan);
}

pub(super) fn surface() -> TextSurface {
    let text = "日本語 ⭐️";
    surface_with_text_area(TextArea::new("editor").value(text), text)
}

pub(super) fn readonly_surface() -> TextSurface {
    let text = "読み取り専用 ⭐️";
    surface_with_text_area(
        TextArea::new("readonly-editor").value(text).readonly(true),
        text,
    )
}

pub(super) fn surface_with_text_area(text_area: TextArea, text: &str) -> TextSurface {
    let labels = TextSurfaceAccessibilityLabels::new()
        .with_label(TextSurfaceAccessibilityActionKind::Copy, "コピー");
    TextSurface::new(
        TextSurfaceProps::new(
            text_area,
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .accessibility_label("編集領域")
        .context_target_label("選択範囲のコンテキスト")
        .accessibility_actions(labels)
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH).row(
                TextSurfaceGutterRow::new(0, "1")
                    .accessibility_label("1 行目")
                    .accessibility_description("現在行")
                    .visual_role("active-line"),
            ),
        ),
    )
}
