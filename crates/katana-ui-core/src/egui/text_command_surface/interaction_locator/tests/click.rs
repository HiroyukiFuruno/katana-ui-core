use super::super::types::OpaqueClickPhase;

use super::super::{
    KucInteractionActionClass, KucInteractionLocatorError, KucInteractionSelector,
    KucOpaqueClickContinuationError,
};

use super::common::{
    CLICK_EVENT_COUNT_THREE, CLICK_FRAME_PRESS, CLICK_FRAME_RELEASE, CLICK_FRAME_SOURCE,
    KUC_FRAME_STEP_ONE, click_geometry_locator, click_selector, locator, target,
};

#[test]
fn click_continuation_starts_with_a_real_pointer_aim_event() {
    use crate::atom::TextArea;
    use crate::egui::text_command_surface::{
        EguiTextCommandSurface, EguiTextCommandSurfaceRoot, TextCommandSurfaceStyle,
    };
    use crate::molecule::command_chrome::{CommandChromeAction, CommandChromeToolbar};
    use crate::text_surface::{TextSurface, TextSurfaceProps, TextSurfaceViewport};

    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("click-aim").value("click aim"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    ));
    let surface = EguiTextCommandSurface::new(text)
        .with_toolbar(CommandChromeToolbar::new().action(CommandChromeAction::new("open", "Open")));
    let mut root = EguiTextCommandSurfaceRoot::with_identity("click-root", surface)
        .expect("click root retains");
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut output = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 180.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| output = Some(root.show(ui, &style)),
    );
    let output = output
        .expect("actual root frame ran")
        .expect("actual root frame renders");
    let mut continuation = output
        .interaction_locator()
        .begin_click(click_selector("open", KucInteractionActionClass::Toolbar))
        .expect("click continuation starts");
    let mut input = egui::RawInput::default();

    continuation
        .apply_to_raw_input_once(&mut input)
        .expect("aim event applies");

    assert!(matches!(
        input.events.as_slice(),
        [egui::Event::PointerMoved(_)]
    ));
}

#[test]
fn click_continuation_reports_missing_action_if_target_disappears() {
    let source = locator(
        "root",
        KUC_FRAME_STEP_ONE,
        vec![target("open", KucInteractionActionClass::Toolbar, false)],
    );
    let mut continuation = source
        .begin_click(KucInteractionSelector::new(
            "open",
            KucInteractionActionClass::Toolbar,
        ))
        .expect("click continuation started");
    let mut input = egui::RawInput::default();

    assert_eq!(continuation.apply_to_raw_input_once(&mut input), Ok(()));
    let next_frame = locator("root", KUC_FRAME_STEP_ONE + 1, Vec::new());
    assert!(matches!(
        continuation.advance(&next_frame),
        Err(KucOpaqueClickContinuationError::Interaction(
            KucInteractionLocatorError::Missing
        ))
    ));
}

#[test]
fn begin_click_fails_closed_when_the_requested_target_is_missing() {
    let source = locator("root", KUC_FRAME_STEP_ONE, Vec::new());

    assert!(matches!(
        source.begin_click(click_selector(
            "missing",
            KucInteractionActionClass::Toolbar,
        )),
        Err(KucInteractionLocatorError::Missing)
    ));
}

#[test]
fn click_event_aim_phase_returns_pointer_move_for_real_target_coordinates() {
    let locator = locator(
        "root",
        KUC_FRAME_STEP_ONE,
        vec![target("open", KucInteractionActionClass::Toolbar, false)],
    );
    let event = locator
        .click_event(
            &click_selector("open", KucInteractionActionClass::Toolbar),
            OpaqueClickPhase::Aim,
        )
        .expect("aim phase should produce pointer-move event");

    assert!(matches!(event, egui::Event::PointerMoved { .. }));
}

#[path = "click/click_continuation_applies_once.rs"]
mod click_continuation_applies_once;

#[path = "click/pointer_and_target.rs"]
mod pointer_and_target;
