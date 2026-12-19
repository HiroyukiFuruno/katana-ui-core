use super::*;

#[test]
fn same_frame_focus_competition_is_document_only_conservative_but_any_still_dispatches() {
    let context = egui::Context::default();
    context.enable_accesskit();
    for policy in [
        KucGlobalActionFocusPolicy::DocumentOnly,
        KucGlobalActionFocusPolicy::Any,
    ] {
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease_with_focus_policy(
                1,
                false,
                true,
                Rc::new(RefCell::new(Vec::new())),
                policy,
            ))
            .expect("retain focus-policy root");
        let (_, initial_output) = frame(&context, &mut root, Vec::new());
        let document_bounds =
            text_input_bounds(&initial_output).expect("document TextInput bounds");
        context.memory_mut(|memory| memory.request_focus(egui::Id::unique("other-input")));
        let (transition, _) = frame(
            &context,
            &mut root,
            vec![
                egui::Event::PointerButton {
                    pos: document_bounds.center(),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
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
        root.forward_global_events_once(&transition, &mut forwarder)
            .expect("authorize focus transition");
        let mut dispatcher = Dispatcher { seen: Vec::new() };
        forwarder
            .0
            .take()
            .expect("focus transition transport")
            .dispatch_once(&mut dispatcher)
            .expect("dispatch focus transition");
        if policy == KucGlobalActionFocusPolicy::Any {
            assert_eq!(dispatcher.seen.len(), 1);
        } else {
            assert!(dispatcher.seen.is_empty());
        }
    }
}

#[test]
fn registered_document_search_and_global_shortcuts_deliver_distinct_targets_once() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_search_action(1))
        .expect("retain registry root");
    let mut targets = Vec::new();
    for modifiers in [
        egui::Modifiers::COMMAND,
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
    ] {
        let (frame, _) = frame(
            &context,
            &mut root,
            vec![egui::Event::Key {
                key: egui::Key::F,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
        );
        let mut forwarder = Forwarder(None);
        root.forward_global_events_once(&frame, &mut forwarder)
            .expect("authorize shortcut");
        let mut dispatcher = Dispatcher { seen: Vec::new() };
        forwarder
            .0
            .take()
            .expect("transport")
            .dispatch_once(&mut dispatcher)
            .expect("dispatch shortcut");
        assert_eq!(dispatcher.seen.len(), 1);
        targets.push(dispatcher.seen.remove(0));
    }
    assert_ne!(targets[0], targets[1]);
    let mut unregistered = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain unregistered root");
    let (frame, _) = frame(
        &context,
        &mut unregistered,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    let mut forwarder = Forwarder(None);
    unregistered
        .forward_global_events_once(&frame, &mut forwarder)
        .expect("authorize unregistered frame");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch unregistered frame");
    assert!(dispatcher.seen.is_empty());
}
