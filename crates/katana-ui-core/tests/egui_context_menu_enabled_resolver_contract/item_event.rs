use super::*;

#[test]
fn cold_open_secondary_pointer_resolves_each_item_once() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let calls = Rc::new(RefCell::new(Vec::<String>::new()));
    let calls_for_resolver = Rc::clone(&calls);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            move |id, _| {
                calls_for_resolver.borrow_mut().push(id.to_owned());
                Ok(true)
            },
            Rc::new(RefCell::new(0)),
        ))
        .expect("root");
    let pointer = egui::pos2(24.0, 24.0);
    let (opened, output) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    )
    .expect("cold open frame");
    assert!(output.platform_output.accesskit_update.is_some());
    let queried = calls.borrow().clone();
    for id in ["context.toggle", "context.parent", "context.child"] {
        assert_eq!(
            queried
                .iter()
                .filter(|candidate| candidate.as_str() == id)
                .count(),
            1
        );
    }
    assert!(!queried.iter().any(|id| id == "context.divider"));
    assert!(
        opened
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "context.toggle",
                KucInteractionActionClass::ContextMenuItem,
            ))
            .is_ok()
    );
}

#[test]
fn resolver_enabled_item_dispatches_one_real_host_event_and_recovers_after_failure() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let host_actions = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_actions(
            1,
            |_, enabled| Ok(enabled),
            Rc::clone(&host_actions),
        ))
        .expect("root");
    let (initial, _) = frame(&context, &mut root, Vec::new()).expect("initial frame");
    let mut open = initial
        .interaction_locator()
        .request_context_open()
        .expect("context target");
    let mut open_input = egui::RawInput::default();
    open.apply_to_raw_input_once(&mut open_input)
        .expect("open input");
    root.synchronize_with_lease(lease_with_actions(
        2,
        |_, enabled| Ok(enabled),
        Rc::clone(&host_actions),
    ))
    .expect("open lease");
    let _ = frame(&context, &mut root, open_input.events).expect("opened frame");
    let (stable, _) = frame(&context, &mut root, Vec::new()).expect("stable open frame");
    let mut click = stable
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "context.toggle",
            KucInteractionActionClass::ContextMenuItem,
        ))
        .expect("enabled context item");
    let mut click_input = egui::RawInput::default();
    click
        .apply_to_raw_input_once(&mut click_input)
        .expect("click input");
    let (clicked, _) = frame(&context, &mut root, click_input.events).expect("clicked frame");
    assert!(host_actions.borrow().is_empty());
    let mut forwarder = Forwarder::default();
    clicked
        .forward_events_once(&mut forwarder)
        .expect("forward once");
    assert_eq!(forwarder.activations, vec!["context.toggle"]);
    assert!(forwarder.context_events >= 1);
    assert_eq!(*host_actions.borrow(), vec!["context.toggle"]);
    let actions_after_first_forward = host_actions.borrow().clone();
    assert!(clicked.forward_events_once(&mut forwarder).is_err());
    assert_eq!(*host_actions.borrow(), actions_after_first_forward);
}

pub(super) fn key_event(key: egui::Key, pressed: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}
