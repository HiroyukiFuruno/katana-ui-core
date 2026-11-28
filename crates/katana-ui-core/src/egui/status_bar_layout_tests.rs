use super::EguiStatusBarAdapter;
use crate::molecule::{
    StatusBar, StatusBarEvent, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment,
};

const NARROW_VIEWPORT_WIDTH: f32 = 120.0;
const NARROW_VIEWPORT_HEIGHT: f32 = 60.0;

fn narrow_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(NARROW_VIEWPORT_WIDTH, NARROW_VIEWPORT_HEIGHT),
        )),
        events,
        ..egui::RawInput::default()
    }
}

#[test]
fn long_center_and_trailing_segments_are_elided_and_cannot_hit_outside_the_root() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-clipped-segments")
        .expect("status bar adapter should retain its platform rasterizer");
    let long_label = "This status segment must never extend beyond its allocated status bar root";
    let mut status = clipped_status(long_label);
    status_frame(&context, &mut adapter, &mut status, Vec::new());
    let root = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .surface_bounds;
    assert_segment_bounds_within_root(&adapter, root);
    let outside_root = egui::pos2(root.x as f32 - 1.0, root.y as f32 + 10.0);
    let output = status_frame(
        &context,
        &mut adapter,
        &mut status,
        pointer_click(outside_root),
    );
    assert!(
        output.is_empty(),
        "outside-root pointer dispatched events: {:?}",
        output
    );
    let inside_trailing = adapter
        .segment_bounds
        .get("trailing")
        .expect("trailing segment keeps clipped interaction bounds")
        .center();
    assert_eq!(
        status_frame(
            &context,
            &mut adapter,
            &mut status,
            pointer_click(inside_trailing)
        ),
        &[StatusBarEvent::SegmentPressed {
            id: "trailing".to_owned(),
        }]
    );
    let plan = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan");
    assert_paint_clips_within_surface(plan);
    assert!(
        adapter
            .raster_evidence()
            .iter()
            .all(|raster| raster.width <= plan.surface_bounds.width)
    );
}

fn clipped_status(long_label: &str) -> StatusBar {
    StatusBar::new("clipped-segments")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("center", long_label)
                .alignment(StatusBarSegmentAlignment::Center)
                .interactive(true),
        )
        .segment(
            StatusBarSegment::new("trailing", long_label)
                .alignment(StatusBarSegmentAlignment::Trailing)
                .interactive(true),
        )
}

fn status_frame(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
    events: Vec<egui::Event>,
) -> Vec<StatusBarEvent> {
    let mut output = None;
    crate::egui::run_ui_discard(context, narrow_input(events), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            output = Some(adapter.show(ui, status).expect("status bar renders"));
        });
    });
    output.expect("status bar frame runs").events().to_vec()
}

fn pointer_click(position: egui::Pos2) -> Vec<egui::Event> {
    std::iter::once(egui::Event::PointerMoved(position))
        .chain(
            [true, false]
                .into_iter()
                .map(|pressed| egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }),
        )
        .collect()
}

fn assert_segment_bounds_within_root(
    adapter: &EguiStatusBarAdapter,
    root: crate::render_model::UiRect,
) {
    for bounds in adapter.segment_bounds.values() {
        assert!(
            bounds.left() >= root.x as f32 && bounds.right() <= root.x as f32 + root.width as f32,
            "segment interaction bounds escaped root {root:?}: {bounds:?}"
        );
    }
}

fn assert_paint_clips_within_surface(plan: &crate::egui::status_bar::StatusBarPaintPlan) {
    for operation in &plan.operations {
        let clip = operation.clip_bounds;
        assert!(clip.x >= plan.surface_bounds.x);
        assert!(clip.y >= plan.surface_bounds.y);
        assert!(
            clip.x.saturating_add_unsigned(clip.width)
                <= plan
                    .surface_bounds
                    .x
                    .saturating_add_unsigned(plan.surface_bounds.width)
        );
        assert!(
            clip.y.saturating_add_unsigned(clip.height)
                <= plan
                    .surface_bounds
                    .y
                    .saturating_add_unsigned(plan.surface_bounds.height)
        );
    }
}
