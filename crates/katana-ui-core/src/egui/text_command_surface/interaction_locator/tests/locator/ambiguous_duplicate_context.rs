use super::*;

#[test]
fn locator_rejects_disabled_missing_ambiguous_and_duplicate_without_raw_mutation() {
    let disabled = locator(
        "root",
        KUC_FRAME_STEP_ONE,
        vec![target("disabled", KucInteractionActionClass::Toolbar, true)],
    );
    assert!(matches!(
        disabled.request(KucInteractionSelector::new(
            "disabled",
            KucInteractionActionClass::Toolbar
        )),
        Err(KucInteractionLocatorError::Disabled)
    ));
    let missing = locator("root", KUC_FRAME_STEP_ONE, Vec::new());
    assert!(matches!(
        missing.request(KucInteractionSelector::new(
            "missing",
            KucInteractionActionClass::Toolbar
        )),
        Err(KucInteractionLocatorError::Missing)
    ));

    let ambiguous = locator(
        "root",
        KUC_FRAME_STEP_ONE,
        vec![
            target("same", KucInteractionActionClass::Toolbar, false),
            target("same", KucInteractionActionClass::Toolbar, false),
        ],
    );
    let selector = KucInteractionSelector::new("same", KucInteractionActionClass::Toolbar);
    assert!(matches!(
        ambiguous.request(selector.clone()),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
    assert!(matches!(
        ambiguous.request(selector),
        Err(KucInteractionLocatorError::Duplicate)
    ));
}

#[test]
fn context_target_resolves_to_secondary_pointer_events() {
    let locator = locator(
        "root",
        3,
        vec![target(
            TEXT_SURFACE_CONTEXT_TARGET_ID,
            KucInteractionActionClass::TextSurfaceContextTarget,
            false,
        )],
    );
    let request = locator
        .request_context_open()
        .expect("current text-surface context target");

    let buttons: Vec<_> = request
        .events
        .iter()
        .filter_map(|event| match event {
            egui::Event::PointerButton {
                button, pressed, ..
            } => Some((*button, *pressed)),
            _ => None,
        })
        .collect();
    assert_eq!(
        buttons,
        vec![
            (egui::PointerButton::Secondary, true),
            (egui::PointerButton::Secondary, false),
        ]
    );
}

#[test]
fn duplicate_context_targets_are_rejected_as_ambiguous() {
    let locator = locator(
        "root",
        3,
        vec![
            target(
                TEXT_SURFACE_CONTEXT_TARGET_ID,
                KucInteractionActionClass::TextSurfaceContextTarget,
                false,
            ),
            target(
                TEXT_SURFACE_CONTEXT_TARGET_ID,
                KucInteractionActionClass::TextSurfaceContextTarget,
                false,
            ),
        ],
    );

    assert!(matches!(
        locator.request_context_open(),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
}

#[test]
fn request_generated_by_previous_frame_is_rejected_after_correlation_changes() {
    let mut previous = locator(
        "root",
        KUC_LOCATOR_OWNER_FRAME,
        vec![target("action", KucInteractionActionClass::Toolbar, false)],
    );
    previous.correlation_fingerprint = "correlation-previous".into();
    let mut current = locator(
        "root",
        KUC_LOCATOR_OWNER_FRAME,
        vec![target("action", KucInteractionActionClass::Toolbar, false)],
    );
    current.correlation_fingerprint = "correlation-current".into();
    let request = previous
        .request(KucInteractionSelector::new(
            "action",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("previous-frame action");
    let mut input = egui::RawInput::default();
    assert_eq!(
        current.queue_request(request, &mut input),
        Err(KucInteractionRequestError::Stale)
    );
    assert!(input.events.is_empty());
}
