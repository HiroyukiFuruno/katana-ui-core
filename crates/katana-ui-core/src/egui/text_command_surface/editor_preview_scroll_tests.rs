use super::*;

use crate::render_model::UiImageSurfaceProps;

const TOP_THRESHOLD: u32 = 50;

const SCREEN_WIDTH: f32 = 300.0;

const SCREEN_HEIGHT: f32 = 200.0;

const PREVIEW_WIDTH: f32 = 200.0;

fn wheel_with_unit(delta: f32, unit: egui::MouseWheelUnit, point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::MouseWheel {
            unit,
            phase: egui::TouchPhase::Move,
            delta: egui::vec2(0.0, delta),
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn wheel(delta: f32, point: egui::Pos2) -> Vec<egui::Event> {
    wheel_with_unit(delta, egui::MouseWheelUnit::Point, point)
}

fn line_wheel(lines: f32, point: egui::Pos2) -> Vec<egui::Event> {
    wheel_with_unit(lines, egui::MouseWheelUnit::Line, point)
}

#[test]
fn real_wheel_clamps_and_same_image_reprojection_preserves_offset() {
    let ctx = egui::Context::default();
    let first = frame(&ctx, &lease(500), wheel(-160.0, egui::pos2(50.0, 50.0))).expect("scroll");
    assert_eq!(first.offset, 160.0);
    assert!(first.back_to_top_visible);
    assert_eq!(first.destination.top(), -160.0);
    assert_eq!(
        frame(&ctx, &lease(500), vec![]).expect("reproject").offset,
        160.0
    );
    assert_eq!(
        frame(&ctx, &lease(500), wheel(-900.0, egui::pos2(50.0, 50.0)))
            .expect("clamp")
            .offset,
        400.0
    );
    assert_eq!(
        frame(&ctx, &lease(500), wheel(900.0, egui::pos2(50.0, 50.0)))
            .expect("clamp")
            .offset,
        0.0
    );
    assert!(
        !frame(&ctx, &lease(500), vec![])
            .expect("top")
            .back_to_top_visible
    );
}

#[test]
fn line_wheel_uses_the_accessible_scroll_step_inside_the_preview() {
    let ctx = egui::Context::default();

    let result = frame(&ctx, &lease(500), line_wheel(-1.0, egui::pos2(50.0, 50.0)))
        .expect("line wheel scroll");

    assert_eq!(result.offset, ACCESSIBLE_SCROLL_STEP);
}

#[test]
fn fit_disabled_small_content_and_wheel_outside_do_not_scroll() {
    let ctx = egui::Context::default();
    assert!(
        frame(
            &ctx,
            &EditorViewportProjectionLease::new(
                UiImageSurfaceProps::new("fit", 1, 1, vec![255; 4]).expect("image")
            ),
            wheel(-400.0, egui::pos2(50.0, 50.0))
        )
        .is_none()
    );
    assert_eq!(
        frame(&ctx, &lease(50), wheel(-400.0, egui::pos2(50.0, 50.0)))
            .expect("small")
            .offset,
        0.0
    );
    assert_eq!(
        frame(&ctx, &lease(500), wheel(-400.0, egui::pos2(250.0, 150.0)))
            .expect("outside")
            .offset,
        0.0
    );
}

#[test]
fn back_to_top_pointer_click_is_once_and_hides_button() {
    let ctx = egui::Context::default();
    let image = lease(500);
    let at_threshold = frame(
        &ctx,
        &image,
        wheel(-(TOP_THRESHOLD as f32), egui::pos2(50.0, 50.0)),
    )
    .expect("threshold scroll");
    assert_eq!(at_threshold.offset, TOP_THRESHOLD as f32);
    assert!(!at_threshold.back_to_top_visible);
    let past_threshold =
        frame(&ctx, &image, wheel(-1.0, egui::pos2(50.0, 50.0))).expect("past threshold scroll");
    assert!(past_threshold.back_to_top_visible);
    let point = button_bounds(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(PREVIEW_WIDTH, 100.0),
    ))
    .center();
    frame(&ctx, &image, vec![egui::Event::PointerMoved(point)]);
    let events = [true, false]
        .map(|pressed| egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec();
    let result = frame(&ctx, &image, events).expect("clicked");
    assert_eq!(result.offset, 0.0);
    assert!(!result.back_to_top_visible);
    assert_eq!(
        frame(&ctx, &image, wheel(-160.0, egui::pos2(50.0, 50.0)))
            .expect("new scroll")
            .offset,
        160.0
    );
}

#[path = "editor_preview_scroll_wheel_unit_tests.rs"]
mod wheel_unit_tests;

#[path = "editor_preview_scroll_tests/accesskit_scroll_frame.rs"]
mod accesskit_scroll_frame;
use accesskit_scroll_frame::{frame, lease};
