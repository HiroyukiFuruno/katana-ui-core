use super::*;

#[test]
fn actual_root_locator_uses_current_response_accesskit_and_one_shot_raw_input() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = root();
    let (initial_full, initial) = render_actual(&context, &mut root, Vec::new());
    assert!(accesskit_has_label(&initial_full, "太字"));
    let missing_input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..egui::RawInput::default()
    };
    let missing_before = raw_input_snapshot(&missing_input);
    assert!(matches!(
        initial.interaction_locator().request_context_open(),
        Err(KucInteractionLocatorError::Missing)
    ));
    assert_eq!(raw_input_snapshot(&missing_input), missing_before);
    let mut search_input = egui::RawInput::default();
    initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "storybook.command-chrome.search:use-regex",
            KucInteractionActionClass::SearchControl,
        ))
        .expect("search control from current frame")
        .apply_to_raw_input_once(&mut search_input)
        .expect("search request");
    assert_eq!(search_input.events.len(), 3);

    let mut raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(fixtures::FRAME_WIDTH, fixtures::FRAME_HEIGHT),
        )),
        ..egui::RawInput::default()
    };
    let mut request = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("toolbar action from current frame");
    assert!(matches!(
        initial
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "inline-bold",
                KucInteractionActionClass::Toolbar,
            )),
        Err(KucInteractionLocatorError::Duplicate)
    ));
    request
        .apply_to_raw_input_once(&mut raw)
        .expect("one-shot request");
    assert_eq!(
        request.apply_to_raw_input_once(&mut raw),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
    assert_eq!(raw.events.len(), 3);
    let (activated_full, activated) = render_actual(&context, &mut root, raw.events);
    assert!(accesskit_has_label(&activated_full, "太字"));
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport: None,
    };
    let receipt = activated
        .events()
        .forward_once(&mut forwarder)
        .expect("activated root event transport");
    assert!(receipt.event_cardinality() > 0);

    let disabled = initial
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "disabled",
            KucInteractionActionClass::Toolbar,
        ));
    assert!(matches!(
        disabled,
        Err(KucInteractionLocatorError::Disabled)
    ));

    let unmapped_input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..egui::RawInput::default()
    };
    let before_unmapped = raw_input_snapshot(&unmapped_input);
    assert!(matches!(
        initial
            .interaction_locator()
            .request(KucInteractionSelector::new(
                "storybook.command-chrome.search:result-summary",
                KucInteractionActionClass::SearchControl,
            )),
        Err(KucInteractionLocatorError::Missing | KucInteractionLocatorError::Hidden)
    ));
    assert_eq!(raw_input_snapshot(&unmapped_input), before_unmapped);
}

#[test]
fn public_locator_debug_does_not_expose_evidence_or_binding_metadata() {
    let output = render(&mut root());
    let locator_debug = format!("{:?}", output.interaction_locator());
    let request = output
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("toolbar request");
    let request_debug = format!("{:?}", request);
    for debug in [locator_debug, request_debug] {
        for forbidden in [
            "egui::Id", "bounds", "label", "Event", "binding", "revision",
        ] {
            assert!(
                !debug.contains(forbidden),
                "public interaction debug leaked `{forbidden}`: {debug}"
            );
        }
    }
}

#[test]
fn root_event_batch_forwards_once_and_returns_a_closed_receipt() -> Result<(), String> {
    let output = render(&mut root());
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport: None,
    };

    let receipt = output
        .events()
        .forward_once(&mut forwarder)
        .map_err(|_| "root event forwarding failed".to_owned())?;

    assert_eq!(forwarder.calls, 1);
    assert!(forwarder.transport.is_some());
    assert_eq!(receipt.root_identity(), "contract.text-command-root");
    assert_eq!(receipt.state_revision(), output.frame().state_revision());
    assert!(!receipt.correlation_fingerprint().is_empty());
    assert!(!receipt.event_batch_fingerprint().is_empty());
    assert!(receipt.consumed_once());
    assert_eq!(receipt.event_cardinality(), 0);

    let second = output.events().forward_once(&mut forwarder);
    assert!(matches!(
        second,
        Err(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)
    ));
    assert_eq!(forwarder.calls, 1);
    Ok(())
}
