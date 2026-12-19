use super::*;

#[test]
fn explicit_target_binding_resolves_one_action_in_a_full_toolbar() {
    let current = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![
            target("bold", KucInteractionActionClass::Toolbar, false),
            target("italic", KucInteractionActionClass::Toolbar, false),
        ],
    );
    let mut request = current
        .request(KucInteractionSelector::new(
            "italic",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("bound toolbar action");
    let mut input = egui::RawInput::default();
    request
        .apply_to_raw_input_once(&mut input)
        .expect("KUC-issued request applies");
    assert_eq!(input.events.len(), REQUEST_EVENT_COUNT_THREE);

    assert!(matches!(
        locator(
            "root",
            KUC_FRAME_STEP_ONE,
            vec![
                target("first", KucInteractionActionClass::Toolbar, false),
                target("second", KucInteractionActionClass::Toolbar, false),
            ],
        )
        .request(KucInteractionSelector::new(
            "missing",
            KucInteractionActionClass::Toolbar,
        )),
        Err(KucInteractionLocatorError::Missing)
    ));
}

#[test]
fn locator_selects_distinct_toolbar_targets_by_action_identity() {
    let locator = locator(
        "root",
        KUC_LOCATOR_REQUEST_REVISION,
        vec![
            target(
                "toolbar-action-a",
                KucInteractionActionClass::Toolbar,
                false,
            ),
            target(
                "toolbar-action-b",
                KucInteractionActionClass::Toolbar,
                false,
            ),
        ],
    );
    let mut input = egui::RawInput::default();
    let a = locator
        .request(KucInteractionSelector::new(
            "toolbar-action-a",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("action-a is available");
    let b = locator
        .request(KucInteractionSelector::new(
            "toolbar-action-b",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("action-b is available");
    locator
        .queue_request(a, &mut input)
        .expect("queue action-a");
    locator
        .queue_request(b, &mut input)
        .expect("queue action-b");
    assert_eq!(
        input
            .events
            .iter()
            .filter(|event| matches!(event, egui::Event::PointerButton { .. }))
            .count(),
        4
    );
}

#[test]
fn generic_accesskit_targets_preserve_every_action_class() {
    let expected = [
        ("status", KucInteractionActionClass::StatusBarSegment),
        ("scope", KucInteractionActionClass::DiagnosticsScope),
        (
            "severity",
            KucInteractionActionClass::DiagnosticsSeverityFilter,
        ),
        ("diagnostic", KucInteractionActionClass::DiagnosticsItem),
        ("fix", KucInteractionActionClass::DiagnosticsFix),
    ];
    let evidence = expected
        .iter()
        .map(|(identity, class)| target(identity, *class, false).evidence)
        .collect::<Vec<_>>();
    let mut targets = Vec::new();
    append_generic_targets(&mut targets, &evidence);

    assert_eq!(targets.len(), expected.len());
    for (identity, class) in expected {
        assert!(targets.iter().any(|target| {
            target.action_identity == identity && target.action_class == class && !target.disabled
        }));
    }
}

#[test]
fn locator_rejects_hidden_and_geometry_ambiguous_targets() {
    let mut hidden = locator(
        "root",
        1,
        vec![target("hidden", KucInteractionActionClass::Toolbar, false)],
    );
    hidden
        .hidden
        .insert(("hidden".to_owned(), KucInteractionActionClass::Toolbar));
    assert!(matches!(
        hidden.request(KucInteractionSelector::new(
            "hidden",
            KucInteractionActionClass::Toolbar
        )),
        Err(KucInteractionLocatorError::Hidden)
    ));

    let mut ambiguous = locator(
        "root",
        1,
        vec![target(
            "ambiguous",
            KucInteractionActionClass::Toolbar,
            false,
        )],
    );
    ambiguous
        .ambiguous_bounds
        .push(crate::render_model::UiRect::new(
            0,
            0,
            TEST_BOUNDS_SIZE_PX,
            TEST_BOUNDS_SIZE_PX,
        ));
    assert!(matches!(
        ambiguous.request(KucInteractionSelector::new(
            "ambiguous",
            KucInteractionActionClass::Toolbar
        )),
        Err(KucInteractionLocatorError::Ambiguous)
    ));
}
