use super::*;

#[test]
fn text_selection_continuation_is_fail_closed_without_floating_output() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.selection-no-floating",
        EguiTextCommandSurface::new(text_surface_fixture()),
    )
    .expect("root construction");

    let initial = render(&context, &mut root, Vec::new());
    let locator = initial.interaction_locator();
    let mut continuation = locator
        .begin_text_selection()
        .expect("text-selection continuation");

    assert_eq!(
        format!("{continuation:?}"),
        "KucOpaqueTextSelectionContinuation(..)"
    );

    let mut aim_input = egui::RawInput::default();
    assert_eq!(continuation.apply_to_raw_input_once(&mut aim_input), Ok(()));
    let mut continuation = continuation
        .advance(render(&context, &mut root, aim_input.events).interaction_locator())
        .expect("selection press phase")
        .expect("selection press continuation");

    let mut press_input = egui::RawInput::default();
    assert_eq!(
        continuation.apply_to_raw_input_once(&mut press_input),
        Ok(())
    );
    let mut continuation = continuation
        .advance(render(&context, &mut root, press_input.events).interaction_locator())
        .expect("selection midpoint phase")
        .expect("selection midpoint continuation");

    let mut midpoint_input = egui::RawInput::default();
    assert_eq!(
        continuation.apply_to_raw_input_once(&mut midpoint_input),
        Ok(())
    );
    let mut continuation = continuation
        .advance(render(&context, &mut root, midpoint_input.events).interaction_locator())
        .expect("selection end phase")
        .expect("selection end continuation");

    let mut end_input = egui::RawInput::default();
    assert_eq!(continuation.apply_to_raw_input_once(&mut end_input), Ok(()));
    let mut continuation = continuation
        .advance(render(&context, &mut root, end_input.events).interaction_locator())
        .expect("selection release phase")
        .expect("selection release continuation");

    let mut release_input = egui::RawInput::default();
    assert_eq!(
        continuation.apply_to_raw_input_once(&mut release_input),
        Ok(())
    );
    let final_error = continuation
        .advance(render(&context, &mut root, release_input.events).interaction_locator())
        .expect_err("floating not visible");
    assert_eq!(
        final_error,
        KucTextSelectionContinuationError::FloatingNotVisible
    );
    assert_eq!(
        format!("{final_error}"),
        "text-selection continuation did not open floating output"
    );
}

#[test]
fn interaction_requests_and_continuations_do_not_leak_payload() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.secret-debug",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_toolbar(fixtures::toolbar_fixture()),
    )
    .expect("root construction");

    let initial = render(&context, &mut root, Vec::new());
    let locator = initial.interaction_locator();
    let mut request = locator
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("toolbar request");

    let mut input = egui::RawInput::default();
    let before = format!("{:?}", request);
    request
        .apply_to_raw_input_once(&mut input)
        .expect("request application");
    let after = format!("{:?}", request);
    assert_eq!(before, "KucOpaqueInteractionRequest(..)");
    assert_eq!(after, "KucOpaqueInteractionRequest(..)");
    assert_eq!(input.events.len(), 3);
    assert_eq!(
        request.apply_to_raw_input_once(&mut input),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
    assert!(format!("{locator:?}").contains("KucInteractionLocator(..)"));

    assert!(matches!(
        locator.request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        )),
        Err(KucInteractionLocatorError::Duplicate)
    ));
    let mut search = render(&context, &mut root, Vec::new())
        .interaction_locator()
        .request(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("second request");
    let mut secondary_input = egui::RawInput::default();
    assert_eq!(search.apply_to_raw_input_once(&mut secondary_input), Ok(()));
    assert_eq!(
        search.apply_to_raw_input_once(&mut secondary_input),
        Err(KucInteractionRequestError::AlreadyQueued)
    );
}

#[test]
fn status_bar_public_evidence_accessors_start_empty() {
    let adapter = EguiStatusBarAdapter::new("v032.status-evidence")
        .expect("status adapter construction should use its matching catalog policy");

    assert!(adapter.artifact_paint_plan().is_none());
    assert!(adapter.raster_evidence().is_empty());
}
