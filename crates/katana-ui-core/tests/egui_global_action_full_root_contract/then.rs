use super::*;

#[test]
fn shortcut_dispatch_can_open_then_close_selection_dialog_with_same_target() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain root");
    let mut delivered = Vec::new();
    for (revision, dialog) in [(1, true), (2, false)] {
        let (toggle_frame, _) = frame(
            &context,
            &mut root,
            vec![egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            }],
        );
        let mut forwarder = Forwarder(None);
        root.forward_global_events_once(&toggle_frame, &mut forwarder)
            .expect("authorize toggle");
        let mut dispatcher = Dispatcher { seen: Vec::new() };
        forwarder
            .0
            .take()
            .expect("transport")
            .dispatch_once(&mut dispatcher)
            .expect("dispatch toggle");
        delivered.extend(dispatcher.seen);
        root.synchronize_selection_dialog(open_query_dialog(revision).open(dialog))
            .expect("project dialog state");
        let _ = frame(&context, &mut root, Vec::new());
    }
    assert_eq!(
        delivered,
        vec![
            KucGlobalActionTarget::from_opaque_bytes(b"same-global-target"),
            KucGlobalActionTarget::from_opaque_bytes(b"same-global-target"),
        ]
    );
}

#[test]
fn covered_action_never_dispatches() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("root");
    let (_, initial) = frame(&context, &mut root, Vec::new());
    let trigger = button(&initial, "Global actions")
        .expect("trigger")
        .1
        .center();
    let (_, opened) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(trigger),
            pointer(trigger, true),
            pointer(trigger, false),
        ],
    );
    let action = button(&opened, "Global action").expect("action").1.center();
    let _ = guarded_frame(&context, &mut root, Vec::new(), false, false, true);
    let _ = guarded_frame(&context, &mut root, Vec::new(), false, false, true);
    let (covered, _) = guarded_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(action),
            pointer(action, true),
            pointer(action, false),
        ],
        false,
        false,
        true,
    );
    let mut f = Forwarder(None);
    root.forward_global_events_once(&covered, &mut f)
        .expect("forward");
    let mut d = Dispatcher { seen: Vec::new() };
    f.0.take()
        .expect("transport")
        .dispatch_once(&mut d)
        .expect("dispatch");
    assert!(d.seen.is_empty(), "covered action cannot dispatch");
}

#[test]
fn global_frame_rejects_pending_pass_then_accepts_once_after_commit() {
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("root");
    let mut pending_frame = None;
    let mut forwarder = Forwarder(None);
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 480.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            }],
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let current = root.show(ui).expect("root frame");
                assert!(
                    root.forward_global_events_once(&current, &mut forwarder)
                        .is_err(),
                    "pending pass cannot forward"
                );
                assert!(forwarder.0.is_none());
                pending_frame = Some(current);
            });
        },
    );
    output.textures_delta.clear();
    let accepted = pending_frame.expect("accepted frame");
    root.forward_global_events_once(&accepted, &mut forwarder)
        .expect("accepted pass");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch");
    assert_eq!(
        dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );
    assert!(
        root.forward_global_events_once(&accepted, &mut forwarder)
            .is_err(),
        "one shot"
    );
}
