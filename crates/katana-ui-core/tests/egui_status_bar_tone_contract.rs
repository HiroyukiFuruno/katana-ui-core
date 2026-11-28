#![cfg(feature = "egui")]

use katana_ui_core::egui::status_bar::{EguiStatusBarAdapter, StatusBarPaintOperationKind};
use katana_ui_core::molecule::{
    StatusBar, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment,
};
use katana_ui_core::render_model::UiTone;

fn rendered_colors(mut status: StatusBar) -> Vec<[u8; 4]> {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-tone-contract").expect("adapter");
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(480.0, 80.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            adapter.show(ui, &mut status).expect("status render");
        },
    );
    output.textures_delta.clear();
    adapter
        .artifact_paint_plan()
        .expect("paint plan")
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { texture, .. } => Some(&texture.rgba_pixels),
            StatusBarPaintOperationKind::Fill { .. } => None,
        })
        .flat_map(|pixels| pixels.as_chunks::<4>().0)
        .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
        .collect()
}

#[test]
fn public_status_tones_reach_single_and_segment_egui_rasters() {
    let neutral = rendered_colors(
        StatusBar::new("status")
            .mode(StatusBarMode::SingleMessage)
            .message("警告")
            .severity(UiTone::Neutral),
    );
    let warning = rendered_colors(
        StatusBar::new("status")
            .mode(StatusBarMode::SingleMessage)
            .message("警告")
            .severity(UiTone::Warning),
    );
    assert_ne!(
        neutral, warning,
        "single message severity must change raster pixels"
    );

    let success = rendered_colors(
        StatusBar::new("status")
            .mode(StatusBarMode::MultiSegment)
            .segment(
                StatusBarSegment::new("success", "完了")
                    .alignment(StatusBarSegmentAlignment::Leading)
                    .tone(UiTone::Success),
            ),
    );
    let danger = rendered_colors(
        StatusBar::new("status")
            .mode(StatusBarMode::MultiSegment)
            .segment(
                StatusBarSegment::new("danger", "失敗")
                    .alignment(StatusBarSegmentAlignment::Trailing)
                    .tone(UiTone::Danger),
            ),
    );
    assert_ne!(
        success, danger,
        "segment tones must retain distinct rasters"
    );
}
