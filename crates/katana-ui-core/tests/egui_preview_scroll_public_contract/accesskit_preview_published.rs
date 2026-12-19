use super::*;

#[test]
fn published_root_preview_accesskit_scrolls_down_and_up_once() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1))
        .expect("root");
    let context = egui::Context::default();
    let (initial, output) = frame(&context, &mut root, Vec::new());
    assert_eq!(initial.preview_scroll_offset(), Some(0.0));
    let node = preview_scroll_node(&output);
    let down = frame(
        &context,
        &mut root,
        vec![accesskit_scroll_event(
            node,
            egui::accesskit::Action::ScrollDown,
        )],
    )
    .0;
    assert_eq!(
        down.preview_scroll_offset(),
        Some(ACCESSIBLE_PREVIEW_SCROLL_STEP)
    );
    assert_eq!(
        frame(&context, &mut root, Vec::new())
            .0
            .preview_scroll_offset(),
        Some(ACCESSIBLE_PREVIEW_SCROLL_STEP)
    );
    root.synchronize_with_lease(projection(2))
        .expect("same image reproject");
    let up = frame(
        &context,
        &mut root,
        vec![accesskit_scroll_event(
            node,
            egui::accesskit::Action::ScrollUp,
        )],
    )
    .0;
    assert_eq!(up.preview_scroll_offset(), Some(0.0));
    assert_eq!(
        frame(&context, &mut root, Vec::new())
            .0
            .preview_scroll_offset(),
        Some(0.0)
    );
}

pub(super) fn accesskit_scroll_event(
    node: egui::accesskit::NodeId,
    action: egui::accesskit::Action,
) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

pub(super) fn accesskit_click_event(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

pub(super) fn node_and_bounds(
    output: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::Rect) {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.label() == Some(label)).then(|| {
                    node.bounds().map(|bounds| {
                        (
                            *id,
                            egui::Rect::from_min_max(
                                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                            ),
                        )
                    })
                })
            })
        })
        .flatten()
        .expect("AccessKit bounds")
}

#[test]
fn published_root_outline_wheel_does_not_scroll_the_underlying_preview() {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection_with_controls(1, true))
        .expect("root");
    let context = egui::Context::default();
    let (_, controls) = frame(&context, &mut root, Vec::new());
    let (operation, operation_bounds) = node_and_bounds(&controls, "show outline");
    let _ = frame(&context, &mut root, vec![accesskit_click_event(operation)]);
    let outline_point = egui::pos2(
        operation_bounds.left() + 20.0,
        operation_bounds.bottom() + 50.0,
    );
    let (output, scrolled_outline) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(outline_point),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                delta: egui::vec2(0.0, -160.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(output.preview_scroll_offset(), Some(0.0));
    assert!(
        scrolled_outline
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("outline entry 8")))
    );
}
