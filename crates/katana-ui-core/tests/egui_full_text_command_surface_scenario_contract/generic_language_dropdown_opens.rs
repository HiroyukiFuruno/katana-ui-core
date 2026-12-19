use super::*;

#[test]
fn generic_language_dropdown_opens_all_choices_and_forwards_a_physical_selection() {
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
    let initial = render_frame(&context, &mut root, egui::RawInput::default());

    assert!(matches!(
        initial
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc.generic-language-00",
                KucInteractionActionClass::DropdownItem,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Hidden)
    ));
    let open_request = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "kuc.rich.block-code",
            KucInteractionActionClass::DropdownTrigger,
        ))
        .expect("closed generic language dropdown has an opaque trigger");
    let mut open_input = egui::RawInput::default();
    initial
        .interaction_locator()
        .queue_request(open_request, &mut open_input)
        .expect("open request queues once");
    let opened = render_frame(&context, &mut root, open_input);

    for index in 1..17 {
        opened
            .interaction_locator()
            .request(KucInteractionSelector::new(
                format!("kuc.generic-language-{index:02}"),
                KucInteractionActionClass::DropdownItem,
            ))
            .expect("all generic language choices are current-frame targets");
    }

    let mut selection = opened
        .interaction_locator()
        .begin_click(KucInteractionSelector::new(
            "kuc.generic-language-00",
            KucInteractionActionClass::DropdownItem,
        ))
        .expect("the visible first generic language choice begins an opaque click trace");
    let mut aim_input = egui::RawInput::default();
    selection
        .apply_to_raw_input_once(&mut aim_input)
        .expect("the opaque selection aim applies exactly once");
    let aimed = render_frame(&context, &mut root, aim_input);
    let mut selection = selection
        .advance(aimed.interaction_locator())
        .expect("the opaque selection aim consumes the immediately following frame")
        .expect("the opaque selection advances to press");

    let mut press_input = egui::RawInput::default();
    selection
        .apply_to_raw_input_once(&mut press_input)
        .expect("the opaque selection press applies exactly once");
    let pressed = render_frame(&context, &mut root, press_input);
    let mut selection = selection
        .advance(pressed.interaction_locator())
        .expect("the opaque selection press consumes the immediately following frame")
        .expect("the opaque selection advances to release");

    let mut release_input = egui::RawInput::default();
    selection
        .apply_to_raw_input_once(&mut release_input)
        .expect("the opaque selection release applies exactly once");
    let selected = render_frame(&context, &mut root, release_input);
    assert!(
        selection
            .advance(selected.interaction_locator())
            .expect("the opaque selection release consumes the immediately following frame")
            .is_none()
    );
    let events = dispatch_events(&selected).toolbar;
    assert!(
        events.contains(&CommandChromeToolbarEvent::DropdownItemActivated {
            action_id: "kuc.rich.block-code".into(),
            item_id: "kuc.generic-language-00".into(),
        }),
        "physical generic-language selection did not emit an item activation: {events:?}"
    );
    assert!(events.contains(&CommandChromeToolbarEvent::DropdownClosed {
        action_id: "kuc.rich.block-code".into(),
        reason: CommandChromeDropdownCloseReason::ItemActivated,
    }));
    let settled = render_frame(&context, &mut root, egui::RawInput::default());
    assert!(matches!(
        settled
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "kuc.generic-language-00",
                KucInteractionActionClass::DropdownItem,
            )),
        Err(katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Hidden)
    ));
}
