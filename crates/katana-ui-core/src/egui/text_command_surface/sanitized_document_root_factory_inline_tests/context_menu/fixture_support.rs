use super::*;

pub(super) fn context_fixture_root(
    calls: &Rc<RefCell<usize>>,
    nested: bool,
    enabled: bool,
    visible: bool,
    capability: bool,
    reject: bool,
) -> super::super::SanitizedDocumentRoot {
    SanitizedDocumentRootFactory::new()
        .retain(context_input(
            1,
            calls.clone(),
            nested,
            enabled,
            visible,
            capability,
            reject,
        ))
        .expect("retain succeeds")
}

const CONTEXT_OPEN_X_OFFSET: f32 = 20.0;
const CONTEXT_OPEN_Y_OFFSET: f32 = 12.0;
pub(super) fn open_context_fixture(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) -> (egui::FullOutput, super::super::SanitizedDocumentRootFrame) {
    let (_, initial) = run_root_frame_events(
        context,
        root,
        vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
    );
    let viewport = initial.output.evidence_text.record.frame.viewport_bounds;
    let point = egui::pos2(
        viewport.x as f32 + CONTEXT_OPEN_X_OFFSET,
        viewport.y as f32 + CONTEXT_OPEN_Y_OFFSET,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(point)]);
    let _ = run_root_frame_events(context, root, vec![secondary_button(point, true)]);
    run_root_frame_events(context, root, vec![secondary_button(point, false)])
}

pub(super) fn assert_context_activation_once(
    frame: &super::super::SanitizedDocumentRootFrame,
    calls: &Rc<RefCell<usize>>,
    route: &str,
) {
    let mut forwarder = RecordingForwarder {
        calls: 0,
        transport_debug: None,
        reject_forwarding: false,
    };
    let context_event_count = frame
        .context_menu_events
        .borrow()
        .as_ref()
        .map_or(0, Vec::len);
    let receipt = frame
        .forward_events_once(&mut forwarder)
        .expect("context forwarding succeeds");
    assert_eq!(
        *calls.borrow(),
        1,
        "route={route} context_events={context_event_count}"
    );
    assert_eq!(receipt.event_cardinality(), 1);
    assert_eq!(forwarder.calls, 1);
    assert_eq!(frame.output.events().event_cardinality(), 0);
    assert_eq!(
        frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(forwarder.calls, 1);
    assert!(!format!("{frame:?}").contains("context-leaf-secret"));
    assert!(!forwarder.transport_debug.unwrap().contains("葉 日本語"));
}

pub(super) fn assert_context_callback_rejected(
    frame: &super::super::SanitizedDocumentRootFrame,
    calls: &Rc<RefCell<usize>>,
) {
    let mut forwarder = RetainingForwarder {
        calls: 0,
        transport_debug: None,
        transport: None,
    };
    assert!(frame.forward_events_once(&mut forwarder).is_ok());
    assert_eq!(*calls.borrow(), 0, "callback rejection pre-dispatch");
    assert_eq!(forwarder.calls, 1);
    assert_eq!(
        forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::OpaqueHostEffect)
    );
    assert_eq!(*calls.borrow(), 1, "callback rejection host dispatch");
    assert_eq!(
        forwarder.dispatch_root_once(),
        Err(SanitizedDocumentRootEventDispatchError::AlreadyConsumed)
    );
    assert_eq!(
        frame.forward_events_once(&mut forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
}

pub(super) fn press_context_leaf(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    opened: &super::super::SanitizedDocumentRootFrame,
) -> egui::Pos2 {
    let item = opened
        .output
        .context_menu_record
        .as_ref()
        .unwrap()
        .items
        .first()
        .unwrap();
    let item_point = egui::pos2(
        item.bounds.x as f32 + item.bounds.width as f32 / 2.0,
        item.bounds.y as f32 + item.bounds.height as f32 / 2.0,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(item_point)]);
    let _ = run_root_frame_events(context, root, vec![pointer_button(item_point, true)]);
    item_point
}
