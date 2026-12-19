use super::*;

#[test]
fn global_menu_escape_and_outside_pointer_dismiss_the_open_menu() {
    for dismiss in [
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        vec![
            egui::Event::PointerMoved(egui::pos2(760.0, 440.0)),
            egui::Event::PointerButton {
                pos: egui::pos2(760.0, 440.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    ] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
            .expect("retain global action root");
        let (_, output) = frame(&context, &mut root, Vec::new());
        let (_, menu_bounds) = button(&output, "Global actions").expect("menu button");
        let _ = frame(
            &context,
            &mut root,
            vec![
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
        let (dismissed, dismissed_output) = frame(&context, &mut root, dismiss);
        assert!(button(&dismissed_output, "Global action").is_none());
        assert!(
            dismissed
                .interaction_locator()
                .request(
                    KucGlobalActionTarget::from_opaque_bytes(b"same-global-target")
                        .interaction_selector()
                )
                .is_err()
        );
    }
}

pub(super) fn assert_idle_repaint_delay(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    disabled: bool,
    case: &str,
) {
    let mut settled = false;
    for _ in 0..IDLE_FRAME_LIMIT {
        let (_, output) = guarded_frame(context, root, Vec::new(), disabled, false, false);
        if output.viewport_output[&egui::ViewportId::ROOT].repaint_delay > Duration::ZERO {
            settled = true;
            break;
        }
    }
    assert!(settled, "{case} should stop requesting immediate repaints");
}

#[test]
fn disabling_parent_closes_open_global_menu_without_dispatch_or_implicit_reopen() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_case(1, false, false))
        .expect("root");
    let (_, initial) = guarded_frame(&context, &mut root, vec![], false, false, false);
    let menu = button(&initial, "Global actions").expect("menu").1.center();
    let (_, opened) = guarded_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(menu),
            pointer(menu, true),
            pointer(menu, false),
        ],
        false,
        false,
        false,
    );
    let action = button(&opened, "Global action")
        .expect("open action")
        .1
        .center();
    let (disabled, hidden) = guarded_frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(action),
            pointer(action, true),
            pointer(action, false),
        ],
        true,
        false,
        false,
    );
    assert!(button(&hidden, "Global action").is_none());
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(&disabled, &mut forwarder)
        .expect("authorize disabled frame");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch disabled frame");
    assert!(dispatcher.seen.is_empty());
    assert_idle_repaint_delay(&context, &mut root, true, "disabled formerly open menu");
    let (_, enabled) = guarded_frame(&context, &mut root, vec![], false, false, false);
    assert!(
        button(&enabled, "Global action").is_none(),
        "reenabling must not reopen the menu"
    );
}
