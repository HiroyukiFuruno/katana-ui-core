use super::{HEIGHT, WIDTH, root};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootOutput, KucGlobalAction,
    KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut, TextCommandSurfaceStyle,
};

fn screen() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(WIDTH as f32, HEIGHT as f32))
}

fn primary_click(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    events: Vec<egui::Event>,
    disabled: bool,
) -> EguiTextCommandSurfaceRootOutput {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(screen()),
            events,
            ..Default::default()
        },
        |ui| {
            let style = TextCommandSurfaceStyle::standard().expect("style");
            if disabled {
                ui.add_enabled_ui(false, |ui| result = Some(root.show(ui, &style)));
            } else {
                result = Some(root.show(ui, &style));
            }
        },
    );
    output.textures_delta.clear();
    result.expect("frame").expect("show")
}

fn has_global_action(frame: &EguiTextCommandSurfaceRootOutput) -> bool {
    frame.accesskit_evidence.iter().any(|entry| {
        entry.target_class
            == crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::GlobalAction
    })
}

#[test]
fn disabled_root_closes_pointer_opened_menu_without_entry_or_event() {
    let mut root = root();
    root.global_actions = Some(KucGlobalActionsProjection::new("Actions").action(
        KucGlobalAction::new(
            KucGlobalActionTarget::from_opaque_bytes(b"disabled-menu-entry"),
            "Disabled menu entry",
            KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
        ),
    ));
    let context = egui::Context::default();

    let initial = render(&context, &mut root, Vec::new(), false);
    assert!(!initial.events().has_global_events());

    let opened = render(
        &context,
        &mut root,
        primary_click(egui::pos2(10.0, 14.0)),
        false,
    );
    assert!(
        root.global_renderer
            .as_ref()
            .is_some_and(|renderer| renderer.is_open())
    );
    assert!(has_global_action(&opened));
    assert!(!opened.events().has_global_events());

    let disabled = render(
        &context,
        &mut root,
        primary_click(egui::pos2(10.0, 42.0)),
        true,
    );
    assert!(
        root.global_renderer
            .as_ref()
            .is_some_and(|renderer| !renderer.is_open())
    );
    assert!(!has_global_action(&disabled));
    assert!(!disabled.events().has_global_events());
}
