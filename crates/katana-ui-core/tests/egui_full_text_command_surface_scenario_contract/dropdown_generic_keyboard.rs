use super::*;

#[test]
fn generic_language_dropdown_reaches_the_final_choice_with_actual_keyboard_input() {
    use katana_ui_core::molecule::command_chrome::{
        CommandChromeDropdownCloseReason, CommandChromeToolbarEvent,
    };

    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("resting scenario issues");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("resting lease"))
        .expect("resting root retains");
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = render_frame(&context, &mut root, full_surface_input());
    let open_request = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.rich.block-code",
            KucInteractionActionClass::DropdownTrigger,
        ))
        .expect("closed generic language dropdown has an opaque trigger");
    let mut open_input = full_surface_input();
    initial
        .interaction_locator()
        .queue_request(open_request, &mut open_input)
        .expect("open request queues once");
    let mut opened = render_frame(&context, &mut root, open_input);
    opened
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.generic-language-00",
            KucInteractionActionClass::DropdownItem,
        ))
        .expect("opened dropdown exposes its initial keyboard focus target");

    for index in 1..17 {
        opened = render_frame(&context, &mut root, key_input(egui::Key::ArrowDown));
        let events = dispatch_events(&opened).toolbar;
        assert!(
            events.contains(&CommandChromeToolbarEvent::DropdownFocusChanged {
                action_id: "kuc.rich.block-code".into(),
                item_id: format!("kuc.generic-language-{index:02}").into(),
            })
        );
    }

    let selected = render_frame(&context, &mut root, key_input(egui::Key::Enter));
    let events = dispatch_events(&selected).toolbar;
    assert!(
        events.contains(&CommandChromeToolbarEvent::DropdownItemActivated {
            action_id: "kuc.rich.block-code".into(),
            item_id: "kuc.generic-language-16".into(),
        }),
        "final generic language keyboard selection did not activate: {events:?}"
    );
    assert!(events.contains(&CommandChromeToolbarEvent::DropdownClosed {
        action_id: "kuc.rich.block-code".into(),
        reason: CommandChromeDropdownCloseReason::ItemActivated,
    }));

    let settled = render_frame(&context, &mut root, full_surface_input());
    assert!(matches!(
        settled
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc.generic-language-16",
                KucInteractionActionClass::DropdownItem,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Hidden)
    ));
}

#[test]
fn generic_language_dropdown_escape_returns_keyboard_focus_to_its_trigger() {
    use katana_ui_core::molecule::command_chrome::{
        CommandChromeDropdownCloseReason, CommandChromeToolbarEvent,
    };

    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("resting scenario issues");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("resting lease"))
        .expect("resting root retains");
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = render_frame(&context, &mut root, full_surface_input());
    let open_request = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.rich.block-code",
            KucInteractionActionClass::DropdownTrigger,
        ))
        .expect("closed generic language dropdown has an opaque trigger");
    let mut open_input = full_surface_input();
    initial
        .interaction_locator()
        .queue_request(open_request, &mut open_input)
        .expect("open request queues once");
    let opened = render_frame(&context, &mut root, open_input);
    opened
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.generic-language-00",
            KucInteractionActionClass::DropdownItem,
        ))
        .expect("generic language dropdown opens before Escape");

    let escaped = render_frame(&context, &mut root, key_input(egui::Key::Escape));
    assert!(dispatch_events(&escaped).toolbar.contains(
        &CommandChromeToolbarEvent::DropdownClosed {
            action_id: "kuc.rich.block-code".into(),
            reason: CommandChromeDropdownCloseReason::Escape,
        }
    ));

    let reopened = render_frame(&context, &mut root, key_input(egui::Key::Enter));
    assert!(dispatch_events(&reopened).toolbar.iter().any(|event| {
        matches!(
            event,
            CommandChromeToolbarEvent::DropdownOpened { action_id, .. }
                if action_id.as_str() == "kuc.rich.block-code"
        )
    }));
    reopened
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.generic-language-00",
            KucInteractionActionClass::DropdownItem,
        ))
        .expect("Escape leaves keyboard focus on the trigger so Enter reopens it");
}
