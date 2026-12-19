use super::*;

#[test]
fn removing_or_disabling_the_projection_invalidates_old_global_action_hits() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain global action root");
    let (_, initial_output) = frame(&context, &mut root, Vec::new());
    let (_, menu_bounds) = button(&initial_output, "Global actions").expect("menu button");
    let (initial, _) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(menu_bounds.center()),
            egui::Event::PointerButton {
                pos: menu_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: menu_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let selector =
        KucGlobalActionTarget::from_opaque_bytes(b"same-global-target").interaction_selector();
    let mut old_hit = initial
        .interaction_locator()
        .request(selector.clone())
        .expect("old global hit");

    root.synchronize_with_lease(lease_without_global_actions(2, false))
        .expect("remove global projection");
    let (removed, _) = frame(&context, &mut root, Vec::new());
    assert!(
        removed
            .interaction_locator()
            .request(selector.clone())
            .is_err()
    );
    let mut stale_input = egui::RawInput::default();
    old_hit
        .apply_to_raw_input_once(&mut stale_input)
        .expect("queue old global hit");
    let (stale_frame, _) = frame(&context, &mut root, stale_input.events);
    let mut stale_forwarder = Forwarder(None);
    root.forward_global_events_once(&stale_frame, &mut stale_forwarder)
        .expect("authorize stale-hit frame");
    let mut stale_dispatcher = Dispatcher { seen: Vec::new() };
    stale_forwarder
        .0
        .take()
        .expect("captured stale-hit transport")
        .dispatch_once(&mut stale_dispatcher)
        .expect("dispatch stale-hit frame");
    assert!(
        stale_dispatcher.seen.is_empty(),
        "old locator hit must not activate after projection removal"
    );

    root.synchronize_with_lease(lease(3, false, false, Rc::new(RefCell::new(Vec::new()))))
        .expect("disable global projection");
    let (_, disabled_output) = frame(&context, &mut root, Vec::new());
    let (_, disabled_menu) = button(&disabled_output, "Global actions").expect("disabled menu");
    let (disabled, _) = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(disabled_menu.center()),
            egui::Event::PointerButton {
                pos: disabled_menu.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: disabled_menu.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(matches!(
        disabled.interaction_locator().request(selector),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Disabled)
    ));
}

#[test]
fn global_transport_becomes_stale_when_selection_dialog_state_changes_before_dispatch() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain root");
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
        .expect("capture global transport");
    let transport = forwarder.0.take().expect("transport");
    root.synchronize_selection_dialog(open_query_dialog(2))
        .expect("change root state before dispatch");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    assert!(transport.dispatch_once(&mut dispatcher).is_err());
    assert!(dispatcher.seen.is_empty());
}
