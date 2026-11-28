use super::*;
use crate::render_model::UiImageSurfaceProps;

const TOP_THRESHOLD: u32 = 50;
const SCREEN_WIDTH: f32 = 300.0;
const SCREEN_HEIGHT: f32 = 200.0;
const PREVIEW_WIDTH: f32 = 200.0;

fn lease(height: u32) -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new(
            "preview",
            100,
            height,
            vec![255; (100 * height * 4) as usize],
        )
        .expect("image"),
    )
    .with_scrollable_preview(TOP_THRESHOLD)
}

fn frame(
    ctx: &egui::Context,
    lease: &EditorViewportProjectionLease,
    events: Vec<egui::Event>,
) -> Option<PreviewScrollLayout> {
    let mut result = None;
    crate::egui::run_ui_discard(
        ctx,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            result = layout(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(PREVIEW_WIDTH, 100.0)),
                lease,
                "same-image",
            );
        },
    );
    result
}

fn accesskit_frame(
    ctx: &egui::Context,
    lease: &EditorViewportProjectionLease,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, PreviewScrollLayout) {
    let mut result = None;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                result = layout(
                    ui,
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(PREVIEW_WIDTH, 100.0)),
                    lease,
                    "accesskit-image",
                );
            });
        },
    );
    output.textures_delta.clear();
    (output, result.expect("scroll layout exists"))
}

fn accesskit_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::ScrollView
                    && node.label() == Some("Preview scroll"))
                .then_some(*node_id)
            })
        })
        .expect("preview scroll AccessKit node")
}

fn accesskit_scroll(node: egui::accesskit::NodeId, action: egui::accesskit::Action) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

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
fn accesskit_scroll_actions_move_the_preview_in_both_directions() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let image = lease(500);
    let (first, initial) = accesskit_frame(&ctx, &image, Vec::new());
    let node = accesskit_scroll_node(&first);
    let scroll_view = first
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(node_id, scroll_view)| (*node_id == node).then_some(scroll_view))
        })
        .expect("preview scroll AccessKit node exists");
    assert!(scroll_view.supports_action(egui::accesskit::Action::ScrollDown));
    assert!(scroll_view.supports_action(egui::accesskit::Action::ScrollUp));
    assert_eq!(initial.offset, 0.0);

    let (_, down) = accesskit_frame(
        &ctx,
        &image,
        vec![accesskit_scroll(node, egui::accesskit::Action::ScrollDown)],
    );
    assert_eq!(down.offset, ACCESSIBLE_SCROLL_STEP);
    let (_, up) = accesskit_frame(
        &ctx,
        &image,
        vec![accesskit_scroll(node, egui::accesskit::Action::ScrollUp)],
    );
    assert_eq!(up.offset, 0.0);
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

#[test]
fn unrelated_accesskit_actions_remain_available_after_preview_scroll_input() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let image = lease(500);
    let (initial, _) = accesskit_frame(&context, &image, Vec::new());
    let node = accesskit_scroll_node(&initial);
    let (_, unchanged) = accesskit_frame(
        &context,
        &image,
        vec![accesskit_scroll(
            node,
            egui::accesskit::Action::ShowContextMenu,
        )],
    );
    assert_eq!(unchanged.offset, 0.0);
    assert!(
        context.input(|input| input.events.iter().any(|event| matches!(event,
            egui::Event::AccessKitActionRequest(request)
                if request.target_node == node
                    && request.action == egui::accesskit::Action::ShowContextMenu
        )))
    );
}

#[path = "editor_preview_scroll_wheel_unit_tests.rs"]
mod wheel_unit_tests;
