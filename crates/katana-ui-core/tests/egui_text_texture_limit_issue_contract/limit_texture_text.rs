use super::*;

pub(super) fn render(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    max_texture_side: usize,
    events: Vec<egui::Event>,
) -> Result<
    (Vec<[usize; 2]>, bool, TextSurfaceFrameRecord),
    katana_ui_core::egui::text_surface::EguiTextSurfaceError,
> {
    let raster = TextSurfaceRasterStyle::new(
        FontToken {
            name: "texture-limit".into(),
            family: FontFamily::Monospace,
            size: 16.0,
            weight: 400,
        },
        [235, 235, 235, 255],
        24.0,
    );
    let paint = TextSurfacePaintStyle {
        background_rgba: [24, 24, 24, 255],
        gutter_background_rgba: [32, 32, 32, 255],
        gutter_paints: Vec::new(),
        selection_rgba: [64, 96, 160, 180],
        preedit_rgba: [255, 196, 64, 255],
        caret_rgba: [255, 255, 255, 255],
        annotation_paints: Vec::new(),
    };
    let mut result = None;
    let full_output = context.run_ui(
        egui::RawInput {
            max_texture_side: Some(max_texture_side),
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960.0, 720.0),
            )),
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                result = Some(adapter.show(ui, surface, &raster, &paint));
            });
        },
    );
    let output = result.expect("adapter output")?;
    let sizes = full_output
        .textures_delta
        .set
        .values()
        .flat_map(|deltas| deltas.iter().map(|delta| delta.image.resolution()))
        .collect();
    let has_visible_pixel = full_output
        .textures_delta
        .set
        .values()
        .flatten()
        .any(|delta| match &delta.image {
            egui::ImageData::Color(image) => image.pixels().iter().any(|pixel| pixel.a() > 0),
        });
    let mut full_output = full_output;
    full_output.textures_delta.clear();
    Ok((sizes, has_visible_pixel, output.record.frame))
}

pub(super) fn assert_texture_limit(sizes: &[[usize; 2]], limit: usize) {
    for [width, height] in sizes {
        assert!(*width <= limit, "texture width {width} exceeds {limit}");
        assert!(*height <= limit, "texture height {height} exceeds {limit}");
    }
}

#[test]
fn long_text_is_tiled_to_each_backend_texture_limit_and_cache_transition()
-> Result<(), Box<dyn std::error::Error>> {
    let source = (1..=240)
        .map(|line| format!("KUC texture limit row {line:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("texture-limit").value(source.clone()),
        vec![UiTextSpan::plain(&source)],
        TextSurfaceViewport::new(0, 0, 960, 720),
    ));
    let (output_4096, visible_4096, _) =
        render(&context, &mut adapter, &mut surface, 4096, Vec::new())?;
    assert!(
        !output_4096.is_empty(),
        "4096 render must deliver texture tiles"
    );
    assert!(visible_4096, "4096 tiles must contain rendered pixels");
    assert_texture_limit(&output_4096, 4096);
    let (output_2048, visible_2048, _) =
        render(&context, &mut adapter, &mut surface, 2048, Vec::new())?;
    assert!(
        output_2048.len() > 1,
        "2048 render must deliver multiple tiles for 240 lines"
    );
    assert!(visible_2048, "2048 tiles must contain rendered pixels");
    assert_texture_limit(&output_2048, 2048);
    assert_eq!(surface.state().text_area.value, source);
    Ok(())
}

#[test]
fn short_japanese_emoji_text_remains_renderable_under_texture_limit()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "日本語⭐️を編集してください。";
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("texture-limit-short").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        TextSurfaceViewport::new(0, 0, 960, 720),
    ));
    let (output, visible, _) = render(&context, &mut adapter, &mut surface, 2048, Vec::new())?;
    assert!(!output.is_empty(), "short text must deliver a texture tile");
    assert!(visible, "short text tile must contain rendered pixels");
    assert_texture_limit(&output, 2048);
    assert_eq!(surface.state().text_area.value, source);
    Ok(())
}
