use super::EguiStatusBarAdapter;

use crate::molecule::{
    StatusBar, StatusBarEvent, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment,
};

const NARROW_VIEWPORT_WIDTH: f32 = 120.0;

const NARROW_VIEWPORT_HEIGHT: f32 = 60.0;

const ALIGNMENT_TARGET_COUNT: usize = 3;

#[test]
fn fitting_alignment_groups_preserve_their_root_anchors() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-root-anchors")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("root-anchors")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("leading", "Leading")
                .alignment(StatusBarSegmentAlignment::Leading),
        )
        .segment(
            StatusBarSegment::new("center", "Center").alignment(StatusBarSegmentAlignment::Center),
        )
        .segment(
            StatusBarSegment::new("trailing", "Trailing")
                .alignment(StatusBarSegmentAlignment::Trailing),
        );

    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(700.0, NARROW_VIEWPORT_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                adapter.show(ui, &mut status).expect("status bar renders");
            });
        },
    );

    let root = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .surface_bounds;
    let leading = adapter.segment_bounds["leading"];
    let center = adapter.segment_bounds["center"];
    let trailing = adapter.segment_bounds["trailing"];
    assert_eq!(leading.left(), root.x as f32);
    assert_eq!(center.center().x, root.x as f32 + root.width as f32 / 2.0);
    assert_eq!(trailing.right(), root.x as f32 + root.width as f32);
}

#[test]
fn asymmetric_fitting_groups_partition_when_their_desired_intervals_overlap() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-asymmetric-columns")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("asymmetric-columns")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("leading", "WWWWWWWWWWWWWWWWWW")
                .alignment(StatusBarSegmentAlignment::Leading)
                .interactive(true),
        )
        .segment(
            StatusBarSegment::new("center", "C")
                .alignment(StatusBarSegmentAlignment::Center)
                .interactive(true),
        );

    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, NARROW_VIEWPORT_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                adapter.show(ui, &mut status).expect("status bar renders");
            });
        },
    );

    let root = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .surface_bounds;
    let leading = adapter.segment_bounds["leading"];
    let center = adapter.segment_bounds["center"];
    assert!(
        leading.left() >= root.x as f32 && leading.right() <= root.x as f32 + root.width as f32
    );
    assert!(center.left() >= root.x as f32 && center.right() <= root.x as f32 + root.width as f32);
    assert!(
        leading.right() <= center.left() || center.right() <= leading.left(),
        "fitting desired intervals must not overlap: {leading:?} and {center:?}"
    );
}

#[path = "status_bar_alignment_layout_tests/alignment_root_long.rs"]
mod alignment_root_long;
