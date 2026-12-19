use super::*;

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl NavigationActionPort for OutlinePort {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

pub(super) fn frame(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    ctx.enable_accesskit();
    let mut output = None;
    let mut full = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            output = Some(root.show(ui).expect("root render"));
        },
    );
    full.textures_delta.clear();
    (output.expect("frame"), full)
}

pub(super) fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn published_root_preview_wheel_and_each_back_to_top_input_preserve_once_semantics() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(projection(1))
            .expect("root");
        let ctx = egui::Context::default();
        frame(&ctx, &mut root, vec![]);
        let (scrolled, full) = frame(&ctx, &mut root, wheel(-160.0));
        assert_eq!(scrolled.preview_scroll_offset(), Some(160.0));
        assert!(scrolled.preview_back_to_top_visible());
        let (node_id, node) = full
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AX")
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some("先頭へ戻る"))
            .expect("top action");
        let id = *node_id;
        let bounds = node.bounds().expect("bounds");
        root.synchronize_with_lease(projection(2))
            .expect("same image reproject");
        assert_eq!(
            frame(&ctx, &mut root, vec![]).0.preview_scroll_offset(),
            Some(160.0)
        );
        let events = match mode {
            "pointer" => {
                let point = egui::pos2(
                    (bounds.x0 + bounds.x1) as f32 / 2.0,
                    (bounds.y0 + bounds.y1) as f32 / 2.0,
                );
                frame(&ctx, &mut root, vec![egui::Event::PointerMoved(point)]);
                [true, false]
                    .map(|pressed| egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    })
                    .to_vec()
            }
            "keyboard" => {
                for _ in 0..16 {
                    if ctx.memory(|memory| {
                        memory
                            .focused()
                            .is_some_and(|focused| focused.accesskit_id() == id)
                    }) {
                        break;
                    }
                    frame(&ctx, &mut root, vec![key(egui::Key::Tab)]);
                }
                assert!(ctx.memory(|memory| {
                    memory
                        .focused()
                        .is_some_and(|focused| focused.accesskit_id() == id)
                }));
                vec![key(egui::Key::Enter)]
            }
            _ => vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_node: id,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    data: None,
                },
            )],
        };
        let result = frame(&ctx, &mut root, events).0;
        assert_eq!(result.preview_scroll_offset(), Some(0.0), "{mode}");
        assert!(!result.preview_back_to_top_visible());
        assert_eq!(
            frame(&ctx, &mut root, wheel(-160.0))
                .0
                .preview_scroll_offset(),
            Some(160.0)
        );
    }
}

pub(super) fn preview_scroll_node(output: &egui::FullOutput) -> egui::accesskit::NodeId {
    let (id, node) = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit tree")
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == egui::accesskit::Role::ScrollView
                && node.label() == Some("Preview scroll")
        })
        .expect("public preview scroll target");
    assert!(node.supports_action(egui::accesskit::Action::ScrollDown));
    assert!(node.supports_action(egui::accesskit::Action::ScrollUp));
    *id
}
