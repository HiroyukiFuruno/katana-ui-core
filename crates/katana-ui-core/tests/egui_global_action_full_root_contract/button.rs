use super::*;

pub(super) fn button(
    output: &egui::FullOutput,
    label: &str,
) -> Option<(egui::accesskit::NodeId, egui::Rect)> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                .then(|| {
                    node.bounds().map(|rect| {
                        (
                            *id,
                            egui::Rect::from_min_max(
                                egui::pos2(rect.x0 as f32, rect.y0 as f32),
                                egui::pos2(rect.x1 as f32, rect.y1 as f32),
                            ),
                        )
                    })
                })
                .flatten()
        })
}

pub(super) fn assert_menu_and_shortcut_are_one_shot_at_scale(scale: f32) {
    let context = egui::Context::default();
    context.set_pixels_per_point(scale);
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

    let (initial, initial_output) = frame(&context, &mut root, Vec::new());
    assert_eq!(context.pixels_per_point(), scale);
    assert!(
        initial
            .interaction_locator()
            .request(KucGlobalActionsProjection::new("Global actions").menu_selector())
            .is_ok(),
        "global menu selector must expose measured bounds"
    );
    let (_, menu_bounds) = button(&initial_output, "Global actions")
        .unwrap_or_else(|| panic!("global action menu AccessKit button was not published"));
    let menu_click = vec![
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
    ];
    let (opened, opened_output) = frame(&context, &mut root, menu_click);
    assert!(
        opened
            .interaction_locator()
            .request(
                KucGlobalActionTarget::from_opaque_bytes(b"same-global-target")
                    .interaction_selector()
            )
            .is_ok(),
        "global action selector must expose measured entry bounds"
    );
    let (_, bounds) = button(&opened_output, "Global action")
        .unwrap_or_else(|| panic!("global action AccessKit menu item was not published"));
    let action_click = vec![
        egui::Event::PointerMoved(bounds.center()),
        egui::Event::PointerButton {
            pos: bounds.center(),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: bounds.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    let (clicked, _) = frame(&context, &mut root, action_click);
    let mut menu_forwarder = Forwarder(None);
    root.forward_global_events_once(&clicked, &mut menu_forwarder)
        .expect("authorize menu event");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    menu_forwarder
        .0
        .take()
        .expect("captured menu transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch menu event");
    assert_eq!(
        dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );
    assert!(
        root.forward_global_events_once(&clicked, &mut Forwarder(None))
            .is_err(),
        "root forwarding is one-shot"
    );

    let (shortcut, _) = frame(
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
    assert!(
        shortcut.forward_events_once(&mut Forwarder(None)).is_err(),
        "global frame requires authenticated forwarding"
    );
    let mut shortcut_forwarder = Forwarder(None);
    root.forward_global_events_once(&shortcut, &mut shortcut_forwarder)
        .expect("authorize shortcut event");
    shortcut_forwarder
        .0
        .take()
        .expect("captured shortcut transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch shortcut event");
    assert_eq!(dispatcher.seen.len(), 2);
}

pub(super) fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
