use super::*;

#[test]
fn context_click_uses_secondary_pointer_for_press_and_release() {
    let source = locator(
        "root",
        KUC_FRAME_STEP_ONE,
        vec![target(
            "context",
            KucInteractionActionClass::TextSurfaceContextTarget,
            false,
        )],
    );
    let selector = click_selector(
        "context",
        KucInteractionActionClass::TextSurfaceContextTarget,
    );
    let mut aim = source.begin_click(selector).expect("context click starts");
    let mut raw = egui::RawInput::default();
    aim.apply_to_raw_input_once(&mut raw).expect("aim applies");

    let pressed_locator = locator(
        "root",
        KUC_FRAME_STEP_ONE + 1,
        vec![target(
            "context",
            KucInteractionActionClass::TextSurfaceContextTarget,
            false,
        )],
    );
    let mut press = aim
        .advance(&pressed_locator)
        .expect("press advances")
        .expect("press step");
    let mut press_raw = egui::RawInput::default();
    press
        .apply_to_raw_input_once(&mut press_raw)
        .expect("press applies");
    assert!(matches!(
        press_raw.events.as_slice(),
        [egui::Event::PointerButton {
            button: egui::PointerButton::Secondary,
            pressed: true,
            ..
        }]
    ));

    let released_locator = locator(
        "root",
        KUC_FRAME_STEP_ONE + 2,
        vec![target(
            "context",
            KucInteractionActionClass::TextSurfaceContextTarget,
            false,
        )],
    );
    let mut release = press
        .advance(&released_locator)
        .expect("release advances")
        .expect("release step");
    let mut release_raw = egui::RawInput::default();
    release
        .apply_to_raw_input_once(&mut release_raw)
        .expect("release applies");
    assert!(matches!(
        release_raw.events.as_slice(),
        [egui::Event::PointerButton {
            button: egui::PointerButton::Secondary,
            pressed: false,
            ..
        }]
    ));
}

#[test]
fn click_continuation_rejects_hidden_duplicate_and_overlapping_targets() {
    fn applied_start() -> super::super::super::KucOpaqueClickContinuation {
        let source = locator(
            "root",
            KUC_FRAME_STEP_ONE,
            vec![target("open", KucInteractionActionClass::Toolbar, false)],
        );
        let mut continuation = source
            .begin_click(click_selector("open", KucInteractionActionClass::Toolbar))
            .expect("click starts");
        continuation
            .apply_to_raw_input_once(&mut egui::RawInput::default())
            .expect("aim applies");
        continuation
    }

    let mut hidden = locator(
        "root",
        KUC_FRAME_STEP_ONE + 1,
        vec![target("open", KucInteractionActionClass::Toolbar, false)],
    );
    hidden
        .hidden
        .insert(("open".to_owned(), KucInteractionActionClass::Toolbar));
    assert!(matches!(
        applied_start().advance(&hidden),
        Err(KucOpaqueClickContinuationError::Interaction(
            KucInteractionLocatorError::Hidden
        ))
    ));

    let duplicate = locator(
        "root",
        KUC_FRAME_STEP_ONE + 1,
        vec![
            target("open", KucInteractionActionClass::Toolbar, false),
            target("open", KucInteractionActionClass::Toolbar, false),
        ],
    );
    assert!(matches!(
        applied_start().advance(&duplicate),
        Err(KucOpaqueClickContinuationError::Interaction(
            KucInteractionLocatorError::Ambiguous
        ))
    ));

    let mut overlapping = locator(
        "root",
        KUC_FRAME_STEP_ONE + 1,
        vec![target("open", KucInteractionActionClass::Toolbar, false)],
    );
    overlapping
        .ambiguous_bounds
        .push(overlapping.targets[0].evidence.bounds);
    assert!(matches!(
        applied_start().advance(&overlapping),
        Err(KucOpaqueClickContinuationError::Interaction(
            KucInteractionLocatorError::Ambiguous
        ))
    ));
}
