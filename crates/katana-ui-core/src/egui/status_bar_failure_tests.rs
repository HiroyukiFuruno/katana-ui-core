use super::{EguiStatusBarAdapter, StatusBarRenderStyle};
use crate::molecule::{StatusBar, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment};

const OVERSIZED_FONT_SIZE_PX: f32 = 2_900.0;
const OVERSIZED_VIEWPORT_WIDTH_PX: f32 = 10_000.0;
const OVERSIZED_VIEWPORT_HEIGHT_PX: f32 = 80.0;

#[test]
fn fresh_adapter_exposes_empty_artifact_and_raster_evidence() {
    let adapter = EguiStatusBarAdapter::new("status-bar-default-evidence")
        .expect("status bar adapter should retain its platform rasterizer");

    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());
}

#[test]
fn unit_adapter_rejects_invalid_rasters_without_retaining_a_partial_plan() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-empty-segment")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("empty-segment")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("empty", ""));
    let mut result = None;

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(adapter.show(ui, &mut status));
    });

    let error = match result.expect("empty-segment frame runs") {
        Ok(_) => panic!("an empty segment must fail closed"),
        Err(error) => error,
    };
    assert_eq!(
        error.to_string(),
        "status-bar raster failed: platform text raster request must not be empty"
    );
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());

    let mut partial = StatusBar::new("partial-failure")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("valid", "Rendered first"))
        .segment(StatusBarSegment::new("invalid", "").alignment(StatusBarSegmentAlignment::Center));
    let mut partial_result = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        partial_result = Some(adapter.show(ui, &mut partial));
    });
    let partial_error = match partial_result.expect("partial-failure frame runs") {
        Ok(_) => panic!("a later invalid segment must fail closed"),
        Err(error) => error,
    };
    assert_eq!(partial_error.to_string(), error.to_string());
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(
        adapter.raster_evidence().is_empty(),
        "a failed frame must not expose evidence from an earlier valid segment"
    );

    assert_empty_message_failure(&context, &mut adapter, &error.to_string());
    assert_oversized_label_failure(&mut adapter);
}

fn assert_empty_message_failure(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    expected: &str,
) {
    let mut status = StatusBar::new("empty-message")
        .mode(StatusBarMode::SingleMessage)
        .message("");
    let mut result = None;
    crate::egui::run_ui_discard(context, egui::RawInput::default(), |ui| {
        result = Some(adapter.show(ui, &mut status))
    });
    let error = result
        .expect("empty-message frame runs")
        .expect_err("an empty single message must fail closed");
    assert_eq!(error.to_string(), expected);
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());
}

fn assert_oversized_label_failure(adapter: &mut EguiStatusBarAdapter) {
    let context = egui::Context::default();
    context.set_pixels_per_point(2.0);
    let mut status = StatusBar::new("oversized-label")
        .mode(StatusBarMode::MultiSegment)
        .segment(StatusBarSegment::new("oversized", "W"));
    let mut style = StatusBarRenderStyle::standard();
    style.font.size = OVERSIZED_FONT_SIZE_PX;
    let mut result = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(OVERSIZED_VIEWPORT_WIDTH_PX, OVERSIZED_VIEWPORT_HEIGHT_PX),
            )),
            ..egui::RawInput::default()
        },
        |ui| result = Some(adapter.show_with_style(ui, &mut status, &style)),
    );
    let error = result
        .expect("oversized-label frame runs")
        .expect_err("a high-DPI oversized label must fail closed");
    assert!(error.to_string().contains("exceeds 16777216 pixel limit"));
    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());
}

#[test]
fn unit_adapter_omits_an_empty_elided_label_without_a_raster_error() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-empty-elision")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("empty-elision")
        .mode(StatusBarMode::SingleMessage)
        .message("A label that cannot fit into a one-pixel status bar");
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1.0, 60.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            adapter
                .show(ui, &mut status)
                .expect("empty elision must render");
        },
    );
    assert!(adapter.raster_evidence().is_empty());
}
