use super::*;

#[test]
fn global_action_ime_focus_and_stale_or_other_root_frames_are_rejected() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_focus_policy(
            1,
            false,
            true,
            Rc::clone(&seen),
            KucGlobalActionFocusPolicy::DocumentOnly,
        ))
        .expect("retain global action root");

    for ime in [
        egui::ImeEvent::Preedit {
            text: "preedit".to_owned(),
            active_range_chars: None,
        },
        egui::ImeEvent::Commit("commit".to_owned()),
    ] {
        let (frame, _) = frame(
            &context,
            &mut root,
            vec![
                egui::Event::Ime(ime),
                egui::Event::Key {
                    key: egui::Key::F,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                },
            ],
        );
        let mut forwarder = Forwarder(None);
        root.forward_global_events_once(&frame, &mut forwarder)
            .expect("IME frame remains an authenticated empty batch");
        let mut dispatcher = Dispatcher { seen: Vec::new() };
        forwarder
            .0
            .take()
            .expect("captured IME transport")
            .dispatch_once(&mut dispatcher)
            .expect("dispatch IME frame");
        assert!(
            dispatcher.seen.is_empty(),
            "IME input must suppress the shortcut"
        );
    }

    context.memory_mut(|memory| memory.request_focus(egui::Id::unique("other-input")));
    let (other_focus, _) = frame(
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
    let mut other_focus_forwarder = Forwarder(None);
    root.forward_global_events_once(&other_focus, &mut other_focus_forwarder)
        .expect("other-focus frame remains authenticated");
    let mut other_focus_dispatcher = Dispatcher { seen: Vec::new() };
    other_focus_forwarder
        .0
        .take()
        .expect("captured other-focus transport")
        .dispatch_once(&mut other_focus_dispatcher)
        .expect("dispatch other-focus frame");
    assert!(
        other_focus_dispatcher.seen.is_empty(),
        "other input focus must suppress the shortcut"
    );

    context.memory_mut(|memory| memory.surrender_focus(egui::Id::unique("other-input")));
    let (stale, _) = frame(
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
    let _ = frame(&context, &mut root, Vec::new());
    assert!(
        root.forward_global_events_once(&stale, &mut Forwarder(None))
            .is_err()
    );

    let mut other = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain other root");
    let (other_frame, _) = frame(
        &context,
        &mut other,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
    );
    assert!(
        root.forward_global_events_once(&other_frame, &mut Forwarder(None))
            .is_err()
    );
}

#[test]
fn captured_global_transport_is_rejected_after_lease_update_and_root_drop_before_dispatch() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain global action root");
    let (frame, _) = frame(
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
    root.forward_global_events_once(&frame, &mut forwarder)
        .expect("capture authenticated global transport");
    let transport = forwarder.0.take().expect("captured transport");
    root.synchronize_with_lease(lease_without_global_actions(2, false))
        .expect("advance lease before dispatch");
    drop(root);

    let mut dispatcher = Dispatcher { seen: Vec::new() };
    assert!(transport.dispatch_once(&mut dispatcher).is_err());
    assert!(
        dispatcher.seen.is_empty(),
        "stale transport must not dispatch global events or sibling classes"
    );
}
