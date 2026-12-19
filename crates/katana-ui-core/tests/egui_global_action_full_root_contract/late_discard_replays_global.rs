use super::*;

#[test]
fn late_discard_replays_global_shortcut_once_without_stale_retry_leakage() {
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("root");
    let _ = frame(&context, &mut root, Vec::new());
    let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut passes = 0;
    let mut confirmed = None;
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
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                confirmed = Some(root.show(ui).expect("global action root frame"));
            });
            let late_discard = std::sync::Arc::clone(&late_discard);
            ui.ctx().on_end_pass(
                "test late public global shortcut discard",
                std::sync::Arc::new(move |ui| {
                    if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                        ui.ctx()
                            .request_discard("late public global shortcut discard");
                    }
                }),
            );
            passes += 1;
        },
    );
    output.textures_delta.clear();
    assert_eq!(passes, 2);

    let confirmed = confirmed.expect("confirmed global action frame");
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(&confirmed, &mut forwarder)
        .expect("confirmed frame forwards global action");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("global action transport")
        .dispatch_once(&mut dispatcher)
        .expect("global action dispatch");
    assert_eq!(
        dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );

    let foreign = egui::ViewportId::from_hash_of("late-public-global-replay-secondary");
    let mut input = egui::RawInput {
        viewport_id: foreign,
        ..egui::RawInput::default()
    };
    input
        .viewports
        .insert(foreign, egui::ViewportInfo::default());
    let mut output = context.run_ui(input, |_| {});
    output.textures_delta.clear();

    let mut retry_passes = 0;
    let mut unrelated = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            unrelated = Some(root.show(ui).expect("global action root frame"));
        });
        if retry_passes == 0 {
            ui.ctx().request_discard("unrelated root retry");
        }
        retry_passes += 1;
    });
    output.textures_delta.clear();
    assert_eq!(retry_passes, 2);
    let mut later_forwarder = Forwarder(None);
    root.forward_global_events_once(
        &unrelated.expect("confirmed unrelated frame"),
        &mut later_forwarder,
    )
    .expect("unrelated frame forwards");
    let mut later_dispatcher = Dispatcher { seen: Vec::new() };
    later_forwarder
        .0
        .take()
        .expect("unrelated transport")
        .dispatch_once(&mut later_dispatcher)
        .expect("unrelated dispatch");
    assert!(later_dispatcher.seen.is_empty());
}
