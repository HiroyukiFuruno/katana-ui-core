use super::*;
use crate::render_model::UiImageSurfaceProps;
const OPAQUE: u8 = 255;
const BUTTON_X: f32 = 72.0;
const BUTTON_Y: f32 = 64.0;
const BUTTON_WIDTH: f32 = 120.0;
const BUTTON_HEIGHT: f32 = 28.0;

fn scrolling_preview_frame(
    context: &egui::Context,
    lease: &EditorViewportProjectionLease,
    texture: &mut Option<(String, egui::TextureId)>,
    painter: &mut NavigationPainter,
    style: &TextCommandSurfaceStyle,
    rect: egui::Rect,
    delta: f32,
) -> EditorPreviewRootOutput {
    let mut output = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(rect),
            events: vec![
                egui::Event::PointerMoved(rect.center()),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    phase: egui::TouchPhase::Move,
                    delta: egui::vec2(0.0, delta),
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        },
        |ui| {
            output = Some(
                render_preview(ui, rect, lease, texture, painter, style, [0, 0, 0, OPAQUE])
                    .expect("scrolling preview"),
            );
        },
    );
    output.expect("preview output")
}

#[test]
fn preview_paint_plan_adds_back_to_top_background_and_label_only_past_threshold() {
    let context = egui::Context::default();
    let lease = EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new("scrolling-preview", 100, 500, vec![OPAQUE; 100 * 500 * 4])
            .expect("preview"),
    )
    .with_scrollable_preview(50);
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0));
    let mut texture = None;
    let mut painter = NavigationPainter::new();
    let style = TextCommandSurfaceStyle::standard().expect("style");

    let at_threshold = scrolling_preview_frame(
        &context,
        &lease,
        &mut texture,
        &mut painter,
        &style,
        rect,
        -50.0,
    );
    assert_eq!(at_threshold.scroll_offset, 50.0);
    assert!(!at_threshold.back_to_top_visible);
    assert_eq!(at_threshold.paint_plan.operations.len(), 2);

    let past_threshold = scrolling_preview_frame(
        &context,
        &lease,
        &mut texture,
        &mut painter,
        &style,
        rect,
        -1.0,
    );
    assert_eq!(past_threshold.scroll_offset, 51.0);
    assert!(past_threshold.back_to_top_visible);
    assert_eq!(past_threshold.paint_plan.operations.len(), 4);
    assert_button_paint(&past_threshold, &style);
}

fn assert_button_paint(past_threshold: &EditorPreviewRootOutput, style: &TextCommandSurfaceStyle) {
    let button = super::super::navigation_paint::ui_rect(egui::Rect::from_min_size(
        egui::pos2(BUTTON_X, BUTTON_Y),
        egui::vec2(BUTTON_WIDTH, BUTTON_HEIGHT),
    ));
    assert_eq!(past_threshold.paint_plan.operations[2].clip_bounds, button);
    assert_eq!(past_threshold.paint_plan.operations[3].clip_bounds, button);
    assert!(matches!(
        &past_threshold.paint_plan.operations[2].kind,
        TextSurfacePaintOperationKind::Fill { bounds, color_rgba }
            if *bounds == button && *color_rgba == style.chrome_paint.action_rgba
    ));
    assert!(matches!(
        &past_threshold.paint_plan.operations[3].kind,
        TextSurfacePaintOperationKind::Texture { texture, .. }
            if !texture.rgba_pixels.is_empty()
    ));
}
