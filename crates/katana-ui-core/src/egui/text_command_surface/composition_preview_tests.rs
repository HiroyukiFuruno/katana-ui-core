use super::super::EditorViewportProjectionLease;
use super::*;
use crate::atom::TextArea;
use crate::render_model::UiImageSurfaceProps;
use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

const VIEWPORT_TEST_WIDTH: f32 = 320.0;
const VIEWPORT_TEST_HEIGHT: f32 = 180.0;
const VIEWPORT_TEST_IMAGE_WIDTH: u32 = 100;
const VIEWPORT_TEST_IMAGE_HEIGHT: u32 = 500;
const VIEWPORT_TEST_THRESHOLD: u32 = 50;
const VIEWPORT_TEST_OPAQUE: u8 = 255;
const VIEWPORT_TEST_RGBA_CHANNELS: u32 = 4;
const VIEWPORT_TEST_SCROLL_DELTA: f32 = -100.0;
const OVERSIZED_FONT_EXTENT: f32 = 2_900.0;

fn editor_viewport_lease() -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new(
            "composition-preview",
            VIEWPORT_TEST_IMAGE_WIDTH,
            VIEWPORT_TEST_IMAGE_HEIGHT,
            vec![
                VIEWPORT_TEST_OPAQUE;
                (VIEWPORT_TEST_IMAGE_WIDTH
                    * VIEWPORT_TEST_IMAGE_HEIGHT
                    * VIEWPORT_TEST_RGBA_CHANNELS) as usize
            ],
        )
        .expect("preview"),
    )
    .with_scrollable_preview(VIEWPORT_TEST_THRESHOLD)
}

fn render_editor_viewport(
    context: &egui::Context,
    adapter: &mut EguiTextCommandSurfaceAdapter,
    surface: &mut EguiTextCommandSurface,
    style: &TextCommandSurfaceStyle,
    viewport: &mut EditorViewportProjectionLease,
    events: Vec<egui::Event>,
) -> Result<EguiTextCommandSurfaceOutput, EguiTextCommandSurfaceError> {
    let mut result = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(VIEWPORT_TEST_WIDTH, VIEWPORT_TEST_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            result = Some(adapter.show_with_tab_strip(
                ui,
                surface,
                style,
                None,
                None,
                None,
                Some(viewport),
                None,
            ));
        },
    );
    result.expect("editor viewport composition result")
}

fn preview_center(output: &EguiTextCommandSurfaceOutput) -> egui::Pos2 {
    let bounds = output
        .preview
        .as_ref()
        .expect("preview")
        .paint_plan
        .surface_bounds;
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

fn preview_scroll_events(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            phase: egui::TouchPhase::Move,
            delta: egui::vec2(0.0, VIEWPORT_TEST_SCROLL_DELTA),
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn has_back_to_top_label_texture(output: &EguiTextCommandSurfaceOutput) -> bool {
    matches!(
        output
            .preview
            .as_ref()
            .and_then(|preview| preview.paint_plan.operations.last())
            .map(|operation| &operation.kind),
        Some(crate::egui::text_surface::TextSurfacePaintOperationKind::Texture { texture, .. })
            if !texture.rgba_pixels.is_empty()
    )
}

#[test]
fn editor_viewport_composition_uses_custom_raster_resources_for_back_to_top_label() {
    let context = egui::Context::default();
    let config = crate::text_raster::PlatformTextRasterConfig::default().with_cache_capacity(1);
    let mut adapter =
        EguiTextCommandSurfaceAdapter::with_text_raster_config(config).expect("adapter");
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(TextSurfaceProps::new(
        TextArea::new("composition-preview-text").value("body"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    )));
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut viewport = editor_viewport_lease();

    let initial = render_editor_viewport(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        &mut viewport,
        Vec::new(),
    )
    .expect("initial render");
    let scrolled = render_editor_viewport(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        &mut viewport,
        preview_scroll_events(preview_center(&initial)),
    )
    .expect("scrolled render");
    assert!(scrolled.preview_back_to_top_visible());
    assert!(has_back_to_top_label_texture(&scrolled));
}

#[test]
fn root_composition_propagates_back_to_top_label_raster_failure() {
    let context = egui::Context::default();
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("adapter");
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(TextSurfaceProps::new(
        TextArea::new("preview-raster-failure").value("body"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    )));
    let mut style = TextCommandSurfaceStyle::standard().expect("style");
    let mut viewport = editor_viewport_lease();
    let initial = render_editor_viewport(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        &mut viewport,
        Vec::new(),
    )
    .expect("initial render");
    style.chrome_raster.font.size = OVERSIZED_FONT_EXTENT;
    style.chrome_raster.line_height_px = OVERSIZED_FONT_EXTENT;
    let error = render_editor_viewport(
        &context,
        &mut adapter,
        &mut surface,
        &style,
        &mut viewport,
        preview_scroll_events(preview_center(&initial)),
    )
    .expect_err("oversized back-to-top raster must fail closed");
    assert!(
        matches!(error, EguiTextCommandSurfaceError::Preview(message)
        if message.contains("exceeds 16777216 pixel limit"))
    );
}
