use super::*;

#[test]
fn global_action_menu_click_and_primary_shift_shortcut_share_target_and_are_one_shot() {
    assert_eq!(
        format!(
            "{:?}",
            KucGlobalActionTarget::from_opaque_bytes(b"private-target")
        ),
        "KucGlobalActionTarget(..)",
        "Debug must keep the host target opaque"
    );
    for scale in [1.0, 2.0] {
        assert_menu_and_shortcut_are_one_shot_at_scale(scale);
    }
}

#[test]
fn global_action_rejects_primary_f_disabled_and_read_only_or_ime_focus_inputs() {
    let context = egui::Context::default();
    context.enable_accesskit();
    for (read_only, enabled) in [(false, false), (true, true)] {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, read_only, enabled, Rc::clone(&seen)))
            .expect("retain global action root");
        let input = vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }];
        let (output, _) = frame(&context, &mut root, input);
        let mut forwarder = Forwarder(None);
        output
            .forward_events_once(&mut forwarder)
            .expect("forward negative input");
        assert!(
            forwarder.0.take().is_some(),
            "negative input still forwards an empty root batch"
        );
        assert!(
            seen.borrow().is_empty(),
            "primary+F must not activate global action"
        );
    }
}

#[test]
fn global_menu_and_primary_shift_shortcut_share_target_without_document_normal_and_readonly() {
    let context = egui::Context::default();
    context.enable_accesskit();
    for (read_only, document) in [(false, false), (false, true), (true, true)] {
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease_case(1, read_only, document))
            .expect("retain case root");
        let (_, initial_output) = frame(&context, &mut root, Vec::new());
        let (_, menu_bounds) = button(&initial_output, "Global actions").expect("menu button");
        let (_, opened_output) = frame(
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
        let (_, action_bounds) = button(&opened_output, "Global action").expect("action row");
        let (menu_frame, _) = frame(
            &context,
            &mut root,
            vec![
                egui::Event::PointerButton {
                    pos: action_bounds.center(),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: action_bounds.center(),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        let mut menu_forwarder = Forwarder(None);
        root.forward_global_events_once(&menu_frame, &mut menu_forwarder)
            .expect("authorize menu");
        let mut menu_dispatcher = Dispatcher { seen: Vec::new() };
        menu_forwarder
            .0
            .take()
            .expect("menu transport")
            .dispatch_once(&mut menu_dispatcher)
            .expect("dispatch menu");
        assert_eq!(
            menu_dispatcher.seen,
            vec![KucGlobalActionTarget::from_opaque_bytes(
                b"same-global-target"
            )]
        );

        let (shortcut_frame, _) = frame(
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
        let mut shortcut_forwarder = Forwarder(None);
        root.forward_global_events_once(&shortcut_frame, &mut shortcut_forwarder)
            .expect("authorize shortcut");
        let mut shortcut_dispatcher = Dispatcher { seen: Vec::new() };
        shortcut_forwarder
            .0
            .take()
            .expect("shortcut transport")
            .dispatch_once(&mut shortcut_dispatcher)
            .expect("dispatch shortcut");
        assert_eq!(
            shortcut_dispatcher.seen, menu_dispatcher.seen,
            "menu and shortcut target must match"
        );
    }
}
