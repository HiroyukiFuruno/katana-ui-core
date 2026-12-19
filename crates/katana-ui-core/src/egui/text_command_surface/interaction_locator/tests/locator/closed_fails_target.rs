use super::*;

#[test]
fn accesskit_activation_fails_closed_for_each_unusable_target_state() {
    let missing = locator("root", KUC_LOCATOR_REQUEST_REVISION, Vec::new());
    assert!(matches!(
        missing.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Missing)
    ));

    let distinct_classes = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![
            target("activate", KucInteractionActionClass::Toolbar, false),
            target(
                "activate",
                KucInteractionActionClass::FloatingToolbar,
                false,
            ),
        ],
    );
    assert!(
        distinct_classes
            .request_accesskit_activation("activate", KucInteractionActionClass::Toolbar)
            .is_ok()
    );
    assert!(
        distinct_classes
            .request_accesskit_activation("activate", KucInteractionActionClass::FloatingToolbar)
            .is_ok()
    );

    let ambiguous = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![
            target("activate", KucInteractionActionClass::Toolbar, false),
            target("activate", KucInteractionActionClass::Toolbar, false),
        ],
    );
    assert!(matches!(
        ambiguous.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Ambiguous)
    ));

    let duplicate = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target(
            "activate",
            KucInteractionActionClass::Toolbar,
            false,
        )],
    );
    duplicate
        .request_accesskit_activation("activate", KucInteractionActionClass::Toolbar)
        .expect("first activation request");
    assert!(matches!(
        duplicate.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Duplicate)
    ));

    let mut hidden = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target(
            "activate",
            KucInteractionActionClass::Toolbar,
            false,
        )],
    );
    hidden
        .hidden
        .insert(("activate".to_owned(), KucInteractionActionClass::Toolbar));
    assert!(matches!(
        hidden.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Hidden)
    ));

    let disabled = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target("activate", KucInteractionActionClass::Toolbar, true)],
    );
    assert!(matches!(
        disabled.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Disabled)
    ));

    let mut overlapping = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![target(
            "activate",
            KucInteractionActionClass::Toolbar,
            false,
        )],
    );
    overlapping
        .ambiguous_bounds
        .push(overlapping.targets[0].evidence.bounds);
    assert!(matches!(
        overlapping.request_accesskit_activation("activate", KucInteractionActionClass::Toolbar),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
}

#[test]
fn disabled_context_target_is_retained_and_fails_closed() {
    let evidence = vec![
        target(
            TEXT_SURFACE_CONTEXT_TARGET_ID,
            KucInteractionActionClass::TextSurfaceContextTarget,
            true,
        )
        .evidence,
    ];
    let mut targets = Vec::new();
    append_text_surface_context_target(&mut targets, &evidence);

    assert_eq!(targets.len(), 1);
    assert!(targets[0].disabled);
    assert_eq!(
        targets[0].action_class,
        KucInteractionActionClass::TextSurfaceContextTarget
    );
    assert_eq!(
        locator("root", KUC_FRAME_STEP_ONE, targets)
            .request_context_open()
            .expect_err("disabled context target must not be requested"),
        KucInteractionLocatorError::Disabled
    );
}
