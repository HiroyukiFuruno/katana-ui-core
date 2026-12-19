use super::*;

pub(super) fn narrow_input(events: Vec<egui::Event>) -> egui::RawInput {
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
fn long_alignment_groups_render_and_hit_test_in_non_overlapping_root_columns() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-alignment-columns")
        .expect("status bar adapter should retain its platform rasterizer");
    let long_label = "This status segment must remain inside its own alignment column";
    let mut status = StatusBar::new("alignment-columns")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("leading", long_label)
                .alignment(StatusBarSegmentAlignment::Leading)
                .interactive(true),
        )
        .segment(
            StatusBarSegment::new("center", long_label)
                .alignment(StatusBarSegmentAlignment::Center)
                .interactive(true),
        )
        .segment(
            StatusBarSegment::new("trailing", long_label)
                .alignment(StatusBarSegmentAlignment::Trailing)
                .interactive(true),
        );

    crate::egui::run_ui_discard(&context, narrow_input(Vec::new()), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            adapter.show(ui, &mut status).expect("status bar renders");
        });
    });

    let root = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .surface_bounds;
    let bounds = ["leading", "center", "trailing"].map(|id| {
        *adapter
            .segment_bounds
            .get(id)
            .unwrap_or_else(|| panic!("{id} segment keeps an interaction target"))
    });
    assert_non_overlapping_root_bounds(root, bounds);
    assert_alignment_target_clicks(&context, &mut adapter, &mut status, bounds);
}

pub(super) fn assert_non_overlapping_root_bounds(
    root: crate::render_model::UiRect,
    bounds: [egui::Rect; ALIGNMENT_TARGET_COUNT],
) {
    for bounds in bounds {
        assert!(
            bounds.left() >= root.x as f32 && bounds.right() <= root.x as f32 + root.width as f32,
            "segment interaction bounds escaped root {root:?}: {bounds:?}"
        );
    }
    for (left_index, left) in bounds.iter().enumerate() {
        for right in &bounds[left_index + 1..] {
            assert!(
                left.right() <= right.left() || right.right() <= left.left(),
                "alignment targets overlap: {left:?} and {right:?}"
            );
        }
    }
}

pub(super) fn assert_alignment_target_clicks(
    context: &egui::Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
    bounds: [egui::Rect; ALIGNMENT_TARGET_COUNT],
) {
    for (id, position) in ["leading", "center", "trailing"]
        .into_iter()
        .zip(bounds.map(|rect| rect.center()))
    {
        let click = pointer_click(position);
        let mut output = None;
        crate::egui::run_ui_discard(context, narrow_input(click), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                output = Some(adapter.show(ui, status).expect("status bar renders"))
            });
        });
        assert_eq!(
            output.expect("click frame runs").events(),
            &[StatusBarEvent::SegmentPressed { id: id.to_owned() }]
        );
    }
}

pub(super) fn pointer_click(position: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn single_long_alignment_keeps_the_full_root_width() {
    let context = egui::Context::default();
    let mut adapter = EguiStatusBarAdapter::new("status-bar-single-long-alignment")
        .expect("status bar adapter should retain its platform rasterizer");
    let mut status = StatusBar::new("single-long-alignment")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new(
                "leading",
                "A single alignment group may use the complete status bar width",
            )
            .alignment(StatusBarSegmentAlignment::Leading),
        );

    crate::egui::run_ui_discard(&context, narrow_input(Vec::new()), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            adapter.show(ui, &mut status).expect("status bar renders");
        });
    });

    let root = adapter
        .artifact_paint_plan()
        .expect("status bar produces a paint plan")
        .surface_bounds;
    let leading = adapter.segment_bounds["leading"];
    assert_eq!(leading.left(), root.x as f32);
    assert_eq!(leading.right(), root.x as f32 + root.width as f32);
}
