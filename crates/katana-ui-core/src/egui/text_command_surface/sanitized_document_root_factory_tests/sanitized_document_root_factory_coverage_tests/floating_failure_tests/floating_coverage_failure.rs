use super::*;

#[test]
fn physical_floating_failure_matrix_is_strict_and_stale_safe() {
    let cases = [
        ("disabled", false, true, true, false),
        ("hidden", true, false, true, false),
    ];
    for (name, enabled, visible, capability, reject) in cases {
        let calls = Rc::new(RefCell::new(0));
        let mut root = coverage_floating_failure_root(&calls, enabled, visible, capability, reject);
        let context = egui::Context::default();
        let (_, selected) = select_floating_surface(&context, &mut root);
        assert_eq!(
            selected
                .command_events
                .borrow()
                .as_ref()
                .map_or(0, Vec::len),
            0,
            "{name} selection event"
        );
        if name == "hidden" {
            assert!(selected.floating_action_rects().is_empty());
        } else {
            let action = selected
                .floating_action_rects()
                .first()
                .copied()
                .expect("disabled action remains physically represented");
            let point = egui::pos2(
                action.x as f32 + action.width as f32 / 2.0,
                action.y as f32 + action.height as f32 / 2.0,
            );
            let _ = run_root_frame_events(&context, &mut root, vec![pointer_button(point, true)]);
            let (_, disabled_frame) =
                run_root_frame_events(&context, &mut root, vec![pointer_button(point, false)]);
            assert_eq!(
                disabled_frame
                    .command_events
                    .borrow()
                    .as_ref()
                    .map_or(0, Vec::len),
                0,
                "{name} activation event"
            );
            coverage_assert_disabled_floating_events(&disabled_frame, name, &calls);
        }
    }
}

#[test]
fn coverage_floating_missing_capability_is_rejected_before_callback() {
    let missing_calls = Rc::new(RefCell::new(0));
    let mut missing_root = coverage_floating_failure_root(&missing_calls, true, true, false, false);
    let missing_context = egui::Context::default();
    let (_, missing_selected) = select_floating_surface(&missing_context, &mut missing_root);
    let missing_action = missing_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("missing capability action bounds");
    let missing_point = coverage_floating_action_center(missing_action);
    let _ = run_root_frame_events(
        &missing_context,
        &mut missing_root,
        vec![pointer_button(missing_point, true)],
    );
    let missing_result = run_root_frame_result(
        &missing_context,
        &mut missing_root,
        vec![pointer_button(missing_point, false)],
    );
    assert!(matches!(
        missing_result,
        Err(SanitizedDocumentRootFactoryError::CommandCapability(
            SanitizedCommandCapabilityRejection::Missing
        ))
    ));
    assert_eq!(*missing_calls.borrow(), 0);
}

#[test]
fn coverage_floating_callback_rejection_is_opaque_and_consumed() {
    let rejection_calls = Rc::new(RefCell::new(0));
    let mut rejection_root =
        coverage_floating_failure_root(&rejection_calls, true, true, true, true);
    let rejection_context = egui::Context::default();
    let (_, rejection_selected) = select_floating_surface(&rejection_context, &mut rejection_root);
    let rejection_action = rejection_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("rejecting action bounds");
    let rejection_point = coverage_floating_action_center(rejection_action);
    let _ = run_root_frame_events(
        &rejection_context,
        &mut rejection_root,
        vec![pointer_button(rejection_point, true)],
    );
    let rejection_frame = run_root_frame_events(
        &rejection_context,
        &mut rejection_root,
        vec![pointer_button(rejection_point, false)],
    )
    .1;
    let mut rejection_forwarder = RetainingForwarder {
        calls: 0,
        transport_debug: None,
        transport: None,
    };
    assert!(
        rejection_frame
            .forward_events_once(&mut rejection_forwarder)
            .is_ok()
    );
    assert_eq!(*rejection_calls.borrow(), 0);
    assert_eq!(rejection_forwarder.calls, 1);
    assert_eq!(
        rejection_forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::OpaqueHostEffect)
    );
    assert_eq!(*rejection_calls.borrow(), 1);
    assert_eq!(
        rejection_forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::AlreadyConsumed)
    );
    assert_eq!(
        rejection_frame.forward_events_once(&mut rejection_forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
}

pub(super) fn coverage_floating_failure_root(
    calls: &Rc<RefCell<usize>>,
    enabled: bool,
    visible: bool,
    capability: bool,
    reject: bool,
) -> super::super::SanitizedDocumentRoot {
    SanitizedDocumentRootFactory::new()
        .retain(floating_command_input(
            1,
            calls.clone(),
            enabled,
            visible,
            capability,
            reject,
        ))
        .expect("retain succeeds")
}

pub(super) fn coverage_floating_action_center(action: crate::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        action.x as f32 + action.width as f32 / 2.0,
        action.y as f32 + action.height as f32 / 2.0,
    )
}
