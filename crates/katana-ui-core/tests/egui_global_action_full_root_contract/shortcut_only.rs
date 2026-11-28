use super::*;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};

#[test]
fn public_shortcut_only_preserves_layout_and_omits_menu_hit_and_accesskit() {
    let baseline_context = egui::Context::default();
    baseline_context.enable_accesskit();
    let mut baseline = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_without_global_actions(1, false))
        .expect("baseline");
    let (_, baseline_output) = frame(&baseline_context, &mut baseline, Vec::new());
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = shortcut_root(true);
    let (initial, output) = frame(&context, &mut root, Vec::new());
    assert_eq!(
        text_input_bounds(&baseline_output),
        text_input_bounds(&output)
    );
    assert!(
        initial
            .interaction_locator()
            .request(KucGlobalActionsProjection::shortcut_only().menu_selector())
            .is_err()
    );
    assert!(
        !output
            .platform_output
            .accesskit_update
            .as_ref()
            .expect("AX")
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Shortcut-only action"))
    );
    let (pressed, _) = frame(&context, &mut root, shortcut_input());
    assert_eq!(
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"shortcut-only-public"
        )],
        dispatch(&root, &pressed)
    );
    let (redraw, _) = frame(&context, &mut root, Vec::new());
    assert!(dispatch(&root, &redraw).is_empty());
}

#[test]
fn public_shortcut_only_keeps_disabled_and_ime_exclusion() {
    for enabled in [false, true] {
        let context = egui::Context::default();
        let mut root = shortcut_root(enabled);
        frame(&context, &mut root, Vec::new());
        let mut input = shortcut_input();
        if enabled {
            input.insert(
                0,
                egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "かな".into(),
                    active_range_chars: None,
                }),
            );
        }
        let (pressed, _) = frame(&context, &mut root, input);
        assert!(dispatch(&root, &pressed).is_empty());
    }
}

fn shortcut_root(enabled: bool) -> EguiTextCommandSurfaceHostRoot {
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"shortcut-only-public"),
        "Shortcut-only action",
        KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
    )
    .enabled(enabled);
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            lease_without_global_actions(1, false)
                .with_global_actions(KucGlobalActionsProjection::shortcut_only().action(action)),
        )
        .expect("shortcut-only root")
}

fn shortcut_input() -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key: egui::Key::F,
            physical_key: Some(egui::Key::F),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        })
        .collect()
}

fn dispatch(
    root: &EguiTextCommandSurfaceHostRoot,
    frame: &EguiTextCommandSurfaceHostRootFrame,
) -> Vec<KucGlobalActionTarget> {
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(frame, &mut forwarder)
        .expect("authorize");
    let transport = forwarder.0.take().expect("transport");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    transport
        .dispatch_once(&mut dispatcher)
        .expect("dispatch once");
    assert!(
        root.forward_global_events_once(frame, &mut Forwarder(None))
            .is_err()
    );
    dispatcher.seen
}
