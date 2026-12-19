const RGBA_CHANNEL_COUNT: usize = 4;

fn rgba_color_count(pixels: &[u8], color: [u8; RGBA_CHANNEL_COUNT]) -> usize {
    let (pixels, remainder) = pixels.as_chunks::<RGBA_CHANNEL_COUNT>();
    assert!(remainder.is_empty());
    pixels.iter().filter(|pixel| **pixel == color).count()
}

#[test]
fn motion_frame_capture_continuation_fails_closed_for_invalid_transition_combo() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Selection);
    let output = render(&egui::Context::default(), &mut root, None);
    let locator = output.interaction_locator();

    let mut frame = invalid_motion_transition_frame();

    let mut no_continuation = None;
    assert!(matches!(
        frame.capture_continuation(locator, &mut no_continuation),
        Err(FullTextCommandSurfaceMotionPlanError::InvalidTransition)
    ));

    let trigger_frame = dropdown_trigger_frame();
    let mut continuation = None;
    trigger_frame
        .capture_continuation(locator, &mut continuation)
        .expect("dropdown continuation opens through capture");
    assert_opaque_motion_debug(continuation.as_ref().expect("continuation retained"));

    assert!(matches!(
        trigger_frame.capture_continuation(locator, &mut continuation),
        Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation)
    ));

    frame.selection_transition = SelectionMotionTransition::Begin;
    frame.find_transition = FindMotionTransition::None;
    frame.dropdown_transition = DropdownMotionTransition::None;
    assert!(matches!(
        frame.capture_continuation(locator, &mut continuation),
        Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation)
    ));

    frame.selection_transition = SelectionMotionTransition::None;
    frame.find_transition = FindMotionTransition::Begin;
    assert!(matches!(
        frame.capture_continuation(locator, &mut continuation),
        Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation)
    ));

    frame.selection_transition = SelectionMotionTransition::None;
    frame.find_transition = FindMotionTransition::None;
    frame.dropdown_transition = DropdownMotionTransition::None;
    assert!(matches!(
        frame.capture_continuation(locator, &mut continuation),
        Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation)
    ));
}

fn dropdown_trigger_frame() -> FullTextCommandSurfaceMotionFrame {
    FullTextCommandSurfaceMotionFrame {
        scenario_id: FullTextCommandSurfaceScenarioId::Selection,
        stage: stage(Vec::new(), 1.0),
        provenance_id: String::from("kuc-motion-trigger"),
        selection_transition: SelectionMotionTransition::None,
        find_transition: FindMotionTransition::None,
        dropdown_transition: DropdownMotionTransition::BeginTrigger,
    }
}

#[path = "opaque/opaque_keeps_motion.rs"]
mod opaque_keeps_motion;
use opaque_keeps_motion::{assert_opaque_motion_debug, invalid_motion_transition_frame};
