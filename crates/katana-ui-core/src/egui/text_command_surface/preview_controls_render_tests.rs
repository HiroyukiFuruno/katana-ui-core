use super::super::navigation_projection::{
    NavigationActionPort, NavigationPortError, NavigationTarget,
};

use super::*;

struct Port;

const CONTROLS_WIDTH: f32 = 320.0;

const CONTROLS_HEIGHT: f32 = 200.0;

#[test]
fn stale_open_operation_closes_and_pin_control_unpins_the_panel() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut lease = PreviewControlsProjectionLease::new(
        vec![
            super::super::preview_controls_projection::PreviewOperation::new(
                "outline",
                "Outline",
                "Open outline",
            ),
        ],
        Port,
    );

    let (initial, _) = frame(&context, &mut lease, Vec::new());
    let (opened_frame, opened) = click(
        &context,
        &mut lease,
        button_bounds(&initial, "Open outline"),
    );
    assert!(!opened.plan.operations.is_empty());
    let (_, unpinned) = click(
        &context,
        &mut lease,
        button_bounds(&opened_frame, "固定解除"),
    );
    assert!(unpinned.submissions.is_empty());
    lease.operations = vec![
        super::super::preview_controls_projection::PreviewOperation::new(
            "replacement",
            "Replacement",
            "Replacement outline",
        ),
    ];
    let (_, cleared) = frame(&context, &mut lease, Vec::new());

    assert!(!cleared.plan.operations.is_empty());
}

#[test]
fn non_finite_viewport_scale_propagates_the_navigation_painter_error() {
    let context = egui::Context::default();
    let mut lease = PreviewControlsProjectionLease::new(
        vec![
            super::super::preview_controls_projection::PreviewOperation::new(
                "invalid-font",
                "Invalid font",
                "Invalid operation font",
            ),
        ],
        Port,
    );
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut result = None;
    let mut input = egui::RawInput::default();
    input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
            native_pixels_per_point: Some(f32::NAN),
            ..egui::ViewportInfo::default()
        },
    );

    crate::egui::run_ui_discard(&context, input, |ui| {
        result = Some(show(ui, controls_bounds(), &mut lease, &style));
    });

    assert!(result.expect("render result").is_err());
}

#[path = "preview_controls_render_tests/bounds_controls_button.rs"]
mod bounds_controls_button;
use bounds_controls_button::{button_bounds, click, controls_bounds, frame};
