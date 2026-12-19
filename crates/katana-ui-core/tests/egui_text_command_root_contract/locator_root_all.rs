use super::*;

pub(super) fn use_all_fixture_contracts() {
    let _ = fixtures::floating_toolbar_fixture();
    let _ = fixtures::toolbar_presentation();
    let _ = fixtures::floating_toolbar_presentation();
    let _ = fixtures::search_presentation();
    let _ = fixtures::search_presentation_state_id();
    let _ = fixtures::script_line_height();
}

pub(super) fn accesskit_has_label(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update.nodes.iter().any(|(_, node)| {
                node.label().is_some_and(|actual| actual.contains(label)) && node.bounds().is_some()
            })
        })
}

#[test]
fn actual_root_locator_rejects_duplicate_action_identities_as_ambiguous() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let toolbar = CommandChromeToolbar::new()
        .action(CommandChromeAction::new("duplicate", "First"))
        .action(CommandChromeAction::new("duplicate", "Second"));
    let surface =
        EguiTextCommandSurface::new(fixtures::text_surface_fixture()).with_toolbar(toolbar);
    let mut root = EguiTextCommandSurfaceRoot::with_identity("contract.ambiguous-root", surface)
        .expect("root construction");
    let (_, output) = render_actual(&context, &mut root, Vec::new());
    assert!(matches!(
        output
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "duplicate",
                KucInteractionActionClass::Toolbar,
            )),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
}

#[test]
fn actual_root_locator_resolves_closed_dropdown_trigger_and_all_seventeen_items() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = root();
    let (_, initial) = render_actual(&context, &mut root, Vec::new());
    let hidden_input = egui::RawInput::default();
    let hidden_before = raw_input_snapshot(&hidden_input);
    let hidden = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "code-01",
            KucInteractionActionClass::DropdownItem,
        ));
    assert!(matches!(hidden, Err(KucInteractionLocatorError::Hidden)));
    assert_eq!(raw_input_snapshot(&hidden_input), hidden_before);
    let mut trigger_input = egui::RawInput::default();
    initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "code-block",
            KucInteractionActionClass::DropdownTrigger,
        ))
        .expect("closed split trigger")
        .apply_to_raw_input_once(&mut trigger_input)
        .expect("trigger request");
    let (opened_full, opened) = render_actual(&context, &mut root, trigger_input.events);
    assert!(accesskit_has_label(&opened_full, "候補 01 ⭐️"));
    for index in 1..=17 {
        let id = format!("code-{index:02}");
        assert!(
            opened
                .interaction_locator()
                .request(KucInteractionSelector::new(
                    id,
                    KucInteractionActionClass::DropdownItem,
                ))
                .is_ok(),
            "dropdown item {index} was not in the current frame"
        );
    }
}

#[test]
fn current_locator_rejects_cross_root_and_prior_revision_requests_without_mutation() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut first_root = root();
    let mut second_root = root_with_identity("contract.other-root");
    let (_, first_frame) = render_actual(&context, &mut first_root, Vec::new());
    let (_, second_frame) = render_actual(&context, &mut second_root, Vec::new());
    let cross_root_request = first_frame
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("first root request");
    let mut cross_root_input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..egui::RawInput::default()
    };
    let before_cross_root = raw_input_snapshot(&cross_root_input);
    assert_eq!(
        second_frame
            .interaction_locator()
            .queue_request(cross_root_request, &mut cross_root_input),
        Err(KucInteractionRequestError::RootMismatch)
    );
    assert_eq!(raw_input_snapshot(&cross_root_input), before_cross_root);

    let mut revision_root = root();
    let (_, initial_frame) = render_actual(&context, &mut revision_root, Vec::new());
    let stale_request = initial_frame
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("initial revision request");
    let mut advance_input = egui::RawInput::default();
    initial_frame
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "storybook.command-chrome.search:use-regex",
            KucInteractionActionClass::SearchControl,
        ))
        .expect("revision-advancing request")
        .apply_to_raw_input_once(&mut advance_input)
        .expect("revision-advancing input");
    let (_, current_frame) = render_actual(&context, &mut revision_root, advance_input.events);
    let mut stale_input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..egui::RawInput::default()
    };
    let before_stale = raw_input_snapshot(&stale_input);
    assert_eq!(
        current_frame
            .interaction_locator()
            .queue_request(stale_request, &mut stale_input),
        Err(KucInteractionRequestError::Stale)
    );
    assert_eq!(raw_input_snapshot(&stale_input), before_stale);
}
