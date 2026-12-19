use super::*;

pub(super) fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            root.show(ui).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}

pub(super) fn bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
                    .map(|rect| {
                        egui::Rect::from_min_max(
                            egui::pos2(rect.x0 as f32, rect.y0 as f32),
                            egui::pos2(rect.x1 as f32, rect.y1 as f32),
                        )
                    })
            })
        })
        .expect(label)
}

pub(super) fn click(output: &egui::FullOutput, label: &str) -> egui::Event {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX update");
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Button && node.label() == Some(label))
        .expect(label);
    let _ = node;
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        target_tree: egui::accesskit::TreeId::ROOT,
        action: egui::accesskit::Action::Click,
        target_node: *id,
        data: None,
    })
}

#[test]
fn public_full_root_reports_group_popup_origin_for_host_projected_operation() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let mut root = mounted(1, Arc::clone(&recorded));
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let group = bounds(&initial, "Group");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(group.center()),
            egui::Event::PointerButton {
                pos: group.center(),
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: group.center(),
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let menu = frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, vec![click(&menu, "Close group")]);
    let records = recorded.lock().unwrap();
    assert!(records.iter().any(|(correlation, operation, origin)| {
        correlation == &TabStripCorrelation::from_opaque_bytes(b"origin-correlation-1")
            && matches!(operation, TabStripProposalOperation::CloseGroup(group) if group == &TabStripGroupTarget::from_opaque_bytes(b"group"))
            && *origin == Some(TabStripProposalOrigin::GroupPopup)
    }));
}

#[test]
fn public_full_root_rejects_disabled_target_without_forwarding() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let mut root = mounted(1, Arc::clone(&recorded));
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let target = bounds(&initial, "Target");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(target.center()),
            egui::Event::PointerButton {
                pos: target.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: target.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(recorded.lock().unwrap().is_empty());
}
