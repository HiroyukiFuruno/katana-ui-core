use super::super::navigation_projection::{
    NavigationActionPort, NavigationPortError, NavigationTarget,
};
use super::*;

struct Port;
impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

const CONTROLS_WIDTH: f32 = 320.0;
const CONTROLS_HEIGHT: f32 = 200.0;

fn controls_bounds() -> egui::Rect {
    egui::Rect {
        min: egui::Pos2 { x: 0.0, y: 0.0 },
        max: egui::Pos2 {
            x: CONTROLS_WIDTH,
            y: CONTROLS_HEIGHT,
        },
    }
}

fn pointer_button(point: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn frame(
    context: &egui::Context,
    lease: &mut PreviewControlsProjectionLease,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, PreviewControlsOutput) {
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(controls_bounds()),
            events,
            ..Default::default()
        },
        |ui| result = Some(show(ui, controls_bounds(), lease, &style)),
    );
    output.textures_delta.clear();
    (
        output,
        result
            .expect("controls frame exists")
            .expect("controls render"),
    )
}

fn button_bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("current preview control bounds")
}

fn click(
    context: &egui::Context,
    lease: &mut PreviewControlsProjectionLease,
    bounds: egui::Rect,
) -> (egui::FullOutput, PreviewControlsOutput) {
    let point = bounds.center();
    let _ = frame(context, lease, vec![pointer_button(point, true)]);
    frame(context, lease, vec![pointer_button(point, false)])
}

#[test]
fn empty_operation_projection_closes_the_panel_without_rendering_controls() {
    let context = egui::Context::default();
    let mut lease = PreviewControlsProjectionLease::new(Vec::new(), Port);
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut result = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(show(
            ui,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 200.0)),
            &mut lease,
            &style,
        ));
    });
    let output = result.expect("render").expect("empty controls render");
    assert!(output.submissions.is_empty());
    assert!(output.plan.operations.is_empty());
}

#[test]
fn enabled_action_operation_submits_through_its_rendered_control() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut lease = PreviewControlsProjectionLease::new(
        vec![
            super::super::preview_controls_projection::PreviewOperation::new(
                "open",
                "Open",
                "Open preview",
            )
            .action(NavigationTarget::new("open")),
        ],
        Port,
    );

    let (initial, _) = frame(&context, &mut lease, Vec::new());
    let (_, output) = click(
        &context,
        &mut lease,
        button_bounds(&initial, "Open preview"),
    );

    assert_eq!(output.submissions.len(), 1);
    assert_eq!(output.submissions[0].target.as_str(), "open");
    assert!(!output.plan.operations.is_empty());
}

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
