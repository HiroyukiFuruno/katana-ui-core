#[path = "failure_contracts/support.rs"]
mod failure_support;
use self::failure_support::*;
use super::command_support::floating_command_input;
use super::root_frame_support::*;
use super::support::*;
use super::*;

#[test]
fn real_invalid_theme_error_maps_to_the_public_render_error() {
    let mut theme = crate::theme::ThemeSnapshot::dark();
    theme.colors.retain(|token| token.name != "accent");
    let style_error =
        crate::egui::text_command_surface::TextCommandSurfaceStyle::from_theme(&theme)
            .expect_err("the actual style route rejects a missing accent token");
    let render_error =
        super::super::super::sanitized_document_root_process::render_style_error(style_error);
    let mut process_theme = crate::theme::ThemeSnapshot::dark();
    process_theme.colors.retain(|token| token.name != "accent");
    let process_error = crate::egui::text_command_surface::TextCommandSurfaceStyle::from_theme(
        &process_theme,
    )
    .map_err(
        super::super::super::sanitized_document_root_process::SanitizedDocumentRootProcessError::from,
    )
    .expect_err("the actual style route rejects a missing accent token");

    assert!(matches!(
        SanitizedDocumentRootFactoryError::from(process_error),
        SanitizedDocumentRootFactoryError::Render(message)
            if message.contains("accent")
    ));
    assert!(render_error.contains("accent"));
}
#[test]
fn physical_floating_failure_matrix_is_strict_and_stale_safe() {
    let cases = [
        ("disabled", false, true, true, false),
        ("hidden", true, false, true, false),
    ];
    for (name, enabled, visible, capability, reject) in cases {
        let calls = Rc::new(RefCell::new(0));
        let mut root = floating_failure_root(&calls, enabled, visible, capability, reject);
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
            assert_disabled_floating_events(&disabled_frame, name, &calls);
        }
    }
}

#[test]
fn floating_missing_capability_is_rejected_before_callback() {
    let missing_calls = Rc::new(RefCell::new(0));
    let mut missing_root = floating_failure_root(&missing_calls, true, true, false, false);
    let missing_context = egui::Context::default();
    let (_, missing_selected) = select_floating_surface(&missing_context, &mut missing_root);
    let missing_action = missing_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("missing capability action bounds");
    let missing_point = floating_action_center(missing_action);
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
fn floating_callback_rejection_is_opaque_and_consumed() {
    let rejection_calls = Rc::new(RefCell::new(0));
    let mut rejection_root = floating_failure_root(&rejection_calls, true, true, true, true);
    let rejection_context = egui::Context::default();
    let (_, rejection_selected) = select_floating_surface(&rejection_context, &mut rejection_root);
    let rejection_action = rejection_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("rejecting action bounds");
    let rejection_point = floating_action_center(rejection_action);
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

#[test]
fn floating_stale_frame_never_invokes_the_callback() {
    let stale_calls = Rc::new(RefCell::new(0));
    let mut stale_root = floating_failure_root(&stale_calls, true, true, true, false);
    let stale_context = egui::Context::default();
    let (_, stale_selected) = select_floating_surface(&stale_context, &mut stale_root);
    let stale_action = stale_selected
        .floating_action_rects()
        .first()
        .copied()
        .expect("stale action bounds");
    let stale_point = floating_action_center(stale_action);
    let _ = run_root_frame_events(
        &stale_context,
        &mut stale_root,
        vec![pointer_button(stale_point, true)],
    );
    let stale_frame = run_root_frame_events(
        &stale_context,
        &mut stale_root,
        vec![pointer_button(stale_point, false)],
    )
    .1;
    assert!(
        stale_root
            .synchronize(floating_command_input(
                2,
                Rc::new(RefCell::new(0)),
                true,
                true,
                true,
                false,
            ))
            .expect("newer same-identity projection synchronizes")
    );
    let mut stale_forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    assert_eq!(
        stale_frame.forward_events_once(&mut stale_forwarder),
        Err(SanitizedDocumentRootEventForwardError::StaleFrame)
    );
    assert_eq!(*stale_calls.borrow(), 0);
    assert_eq!(stale_forwarder.calls, 0);
    assert_eq!(
        stale_frame.forward_events_once(&mut stale_forwarder),
        Err(SanitizedDocumentRootEventForwardError::StaleFrame)
    );
}

fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}
