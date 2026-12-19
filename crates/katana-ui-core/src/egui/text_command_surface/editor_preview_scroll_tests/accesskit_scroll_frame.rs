use super::*;

pub(super) fn lease(height: u32) -> EditorViewportProjectionLease {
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

pub(super) fn frame(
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

pub(super) fn accesskit_frame(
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

pub(super) fn accesskit_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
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

pub(super) fn accesskit_scroll(
    node: egui::accesskit::NodeId,
    action: egui::accesskit::Action,
) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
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
