use super::*;

#[test]
fn search_trace_one_shot_and_fail_closed_when_not_applied() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.search-linear",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_search_strip(fixtures::search_fixture(false)),
    )
    .expect("root construction");
    let mut other = EguiTextCommandSurfaceRoot::with_identity(
        "v032.search-linear-other",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_search_strip(fixtures::search_fixture(false)),
    )
    .expect("other root construction");

    let initial = render(&context, &mut root, Vec::new());
    let locator = initial.interaction_locator();
    let trace = locator
        .begin_search_trace()
        .expect("search trace starts from query");
    assert_eq!(format!("{trace:?}"), "KucOpaqueSearchTraceContinuation(..)");

    assert!(matches!(
        trace.advance(locator),
        Err(KucSearchTraceContinuationError::NotApplied)
    ));

    let fresh_output = render(&context, &mut root, Vec::new());
    let fresh_locator = fresh_output.interaction_locator();
    let mut trace = fresh_locator
        .begin_search_trace()
        .expect("search trace starts from query");
    let mut input = egui::RawInput::default();
    assert_eq!(trace.apply_to_raw_input_once(&mut input), Ok(()));
    assert_eq!(
        trace.apply_to_raw_input_once(&mut input),
        Err(KucSearchTraceContinuationError::AlreadyApplied)
    );
    let focused_output = render(&context, &mut root, input.events);
    let _focused = focused_output.interaction_locator();
    let other_output = render(&context, &mut other, Vec::new());
    let other_locator = other_output.interaction_locator();
    assert!(matches!(
        trace.advance(other_locator),
        Err(KucSearchTraceContinuationError::RootMismatch),
    ));
}

#[test]
fn click_continuation_is_one_shot_and_fail_closed_for_unapplied_or_wrong_root() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRoot::with_identity(
        "v032.click-failclosed",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_toolbar(fixtures::toolbar_fixture()),
    )
    .expect("root construction");
    let mut other = EguiTextCommandSurfaceRoot::with_identity(
        "v032.click-other",
        EguiTextCommandSurface::new(fixtures::text_surface_fixture())
            .with_toolbar(fixtures::toolbar_fixture()),
    )
    .expect("other root construction");

    let locator_output = render(&context, &mut root, Vec::new());
    let locator = locator_output.interaction_locator();
    let continuation = locator
        .begin_click(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("click continuation");

    assert!(matches!(
        continuation.advance(locator),
        Err(KucOpaqueClickContinuationError::NotApplied)
    ));

    let other_locator_output = render(&context, &mut other, Vec::new());
    let other_locator = other_locator_output.interaction_locator();
    let mismatch_output = render(&context, &mut root, Vec::new());
    let mut mismatch = mismatch_output
        .interaction_locator()
        .begin_click(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("click continuation");
    let mut mismatch_raw = egui::RawInput::default();
    assert_eq!(mismatch.apply_to_raw_input_once(&mut mismatch_raw), Ok(()));
    assert!(matches!(
        mismatch.advance(other_locator),
        Err(KucOpaqueClickContinuationError::RootMismatch)
    ));

    let mut applied = render(&context, &mut root, Vec::new())
        .interaction_locator()
        .begin_click(KucInteractionSelector::new(
            "inline-bold",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("click continuation");
    let mut raw = egui::RawInput::default();
    assert_eq!(applied.apply_to_raw_input_once(&mut raw), Ok(()));
    let pressed_output = render(&context, &mut root, raw.events.clone());
    let pressed_locator = pressed_output.interaction_locator();
    let mut pressed = applied
        .advance(pressed_locator)
        .expect("click press phase")
        .expect("click continuation advanced");
    assert_eq!(format!("{pressed:?}"), "KucOpaqueClickContinuation(..)");
    let mut press_raw = raw;
    assert_eq!(pressed.apply_to_raw_input_once(&mut press_raw), Ok(()));

    let release_output = render(&context, &mut root, press_raw.events);
    let release_locator = release_output.interaction_locator();
    let mut release = pressed
        .advance(release_locator)
        .expect("click continuation progresses to release")
        .expect("click continuation in release phase");
    assert_eq!(format!("{release:?}"), "KucOpaqueClickContinuation(..)");
    let mut release_raw = egui::RawInput::default();
    assert_eq!(release.apply_to_raw_input_once(&mut release_raw), Ok(()));

    let done_output = render(&context, &mut root, release_raw.events);
    let done_locator = done_output.interaction_locator();
    assert_eq!(
        release
            .advance(done_locator)
            .expect("click continuation completed")
            .map(|_| ()),
        None
    );
}

#[test]
fn interaction_error_types_for_hidden_and_stale_paths_are_stable() {
    let missing_error = KucInteractionLocatorError::Missing;
    assert_eq!(format!("{missing_error}"), "interaction action is missing");
    let disabled_error = KucInteractionLocatorError::Disabled;
    assert_eq!(
        format!("{disabled_error}"),
        "interaction action is disabled"
    );
    let hidden_error = KucInteractionLocatorError::Hidden;
    assert_eq!(format!("{hidden_error}"), "interaction action is hidden");
    let ambiguous_error = KucInteractionLocatorError::Ambiguous;
    assert_eq!(
        format!("{ambiguous_error}"),
        "interaction action is ambiguous"
    );
}
