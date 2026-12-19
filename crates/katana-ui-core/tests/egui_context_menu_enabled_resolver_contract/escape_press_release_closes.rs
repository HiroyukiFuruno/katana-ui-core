use super::*;

#[test]
fn escape_press_release_closes_menu_and_stops_enabled_queries() {
    let context = egui::Context::default();
    let calls = Rc::new(RefCell::new(0usize));
    let calls_for_resolver = Rc::clone(&calls);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(
            1,
            move |_, enabled| {
                *calls_for_resolver.borrow_mut() += 1;
                Ok(enabled)
            },
            Rc::new(RefCell::new(0)),
        ))
        .expect("root");
    let (initial, _) = frame(&context, &mut root, Vec::new()).expect("initial");
    let mut open = initial
        .interaction_locator()
        .request_context_open()
        .expect("context target");
    let mut open_input = egui::RawInput::default();
    open.apply_to_raw_input_once(&mut open_input)
        .expect("open input");
    assert_eq!(
        open_input
            .events
            .iter()
            .filter(|event| matches!(
                event,
                egui::Event::PointerButton {
                    button: egui::PointerButton::Secondary,
                    ..
                }
            ))
            .count(),
        2
    );
    let calls_for_open = Rc::clone(&calls);
    root.synchronize_with_lease(lease(
        2,
        move |_, enabled| {
            *calls_for_open.borrow_mut() += 1;
            Ok(enabled)
        },
        Rc::new(RefCell::new(0)),
    ))
    .expect("open lease");
    let (opened, _) = frame(&context, &mut root, open_input.events).expect("opened");
    assert!(
        opened
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "context.toggle",
                KucInteractionActionClass::ContextMenuItem,
            ))
            .is_ok()
    );
    let queried = *calls.borrow();
    assert!(queried > 0);

    frame(
        &context,
        &mut root,
        vec![key_event(egui::Key::Escape, true)],
    )
    .expect("escape press");
    let after_press = *calls.borrow();
    frame(
        &context,
        &mut root,
        vec![key_event(egui::Key::Escape, false)],
    )
    .expect("escape release");
    let after_release = *calls.borrow();
    let (idle, idle_output) = frame(&context, &mut root, Vec::new()).expect("idle after escape");
    let after_idle = *calls.borrow();
    assert_eq!(after_press, queried);
    assert_eq!(after_release, after_press);
    assert_eq!(after_idle, after_release);
    assert!(
        !idle_output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Toggle")))
    );
    assert!(
        idle.interaction_locator()
            .request(KucInteractionSelector::new(
                "context.toggle",
                KucInteractionActionClass::ContextMenuItem,
            ))
            .is_err()
    );
}
