use super::*;

#[test]
fn request_is_opaque_and_raw_input_is_mutated_once() {
    let locator = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target("bold", KucInteractionActionClass::Toolbar, false)],
    );
    assert_eq!(locator.state_revision(), KUC_LOCATOR_REQUEST_REVISION);
    let selector = KucInteractionSelector::new("bold", KucInteractionActionClass::Toolbar);
    let mut request = locator.request(selector).expect("current action");
    let mut input = egui::RawInput::default();

    request
        .apply_to_raw_input_once(&mut input)
        .expect("first application");
    assert_eq!(input.events.len(), REQUEST_EVENT_COUNT_THREE);
    assert_eq!(
        request.apply_to_raw_input_once(&mut input),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
    assert_eq!(input.events.len(), REQUEST_EVENT_COUNT_THREE);

    let queued_locator = super::super::common::locator(
        "queued-root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target("queued", KucInteractionActionClass::Toolbar, false)],
    );
    let queued_request = queued_locator
        .request(KucInteractionSelector::new(
            "queued",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("current queued action");
    let mut queued_input = egui::RawInput::default();
    queued_locator
        .queue_request(queued_request, &mut queued_input)
        .expect("current request queues through its owner locator");
    assert_eq!(queued_input.events.len(), REQUEST_EVENT_COUNT_THREE);
}

#[test]
fn accesskit_activation_targets_the_current_resolved_response_node_once() {
    let current = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target(
            "activate",
            KucInteractionActionClass::Toolbar,
            false,
        )],
    );
    let expected_node = egui::Id::unique(("test", "activate")).accesskit_id();
    let mut request = current
        .request_accesskit_activation("activate", KucInteractionActionClass::Toolbar)
        .expect("current actionable target");
    let mut input = egui::RawInput::default();

    request
        .apply_to_raw_input_once(&mut input)
        .expect("one-shot request applies");
    assert!(matches!(
        input.events.as_slice(),
        [egui::Event::AccessKitActionRequest(request)]
            if request.action == egui::accesskit::Action::Click
                && request.target_tree == egui::accesskit::TreeId::ROOT
                && request.target_node == expected_node
    ));
    assert_eq!(
        request.apply_to_raw_input_once(&mut input),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
}

#[test]
fn root_and_revision_mismatch_do_not_mutate_raw_input() {
    let owner = locator(
        "owner",
        KUC_LOCATOR_OWNER_FRAME,
        vec![target("action", KucInteractionActionClass::Toolbar, false)],
    );
    let other_root = locator(
        "other",
        KUC_LOCATOR_OWNER_FRAME,
        vec![target("action", KucInteractionActionClass::Toolbar, false)],
    );
    let request = other_root
        .request(KucInteractionSelector::new(
            "action",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("other root action");
    let mut input = egui::RawInput::default();

    assert_eq!(
        owner.queue_request(request, &mut input),
        Err(KucInteractionRequestError::RootMismatch)
    );
    assert!(input.events.is_empty());

    let stale = KucOpaqueInteractionRequest {
        root_identity: "owner".to_owned(),
        state_revision: KUC_LOCATOR_STALE_FRAME,
        correlation_fingerprint: "correlation-8".to_owned(),
        events: vec![egui::Event::Copy],
        queued: false,
    };
    assert_eq!(
        owner.queue_request(stale, &mut input),
        Err(KucInteractionRequestError::Stale)
    );
    assert!(input.events.is_empty());

    let stale_correlation = KucOpaqueInteractionRequest {
        root_identity: "owner".to_owned(),
        state_revision: KUC_LOCATOR_OWNER_FRAME,
        correlation_fingerprint: "different-event-batch".to_owned(),
        events: vec![egui::Event::Copy],
        queued: false,
    };
    assert_eq!(
        owner.queue_request(stale_correlation, &mut input),
        Err(KucInteractionRequestError::Stale)
    );
    assert!(input.events.is_empty());
    let current = owner
        .request(KucInteractionSelector::new(
            "action",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("owner action");
    assert!(owner.queue_request(current, &mut input).is_ok());
    assert!(!input.events.is_empty());
}
