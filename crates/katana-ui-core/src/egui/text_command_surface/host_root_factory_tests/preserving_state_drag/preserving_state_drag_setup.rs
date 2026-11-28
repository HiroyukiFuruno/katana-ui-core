use super::*;
use crate::egui::text_command_surface::TabStripProjectionLease;

pub(super) struct PreservingDragScenario {
    pub(super) root: EguiTextCommandSurfaceHostRoot,
    pub(super) context: egui::Context,
    pub(super) target: TabStripTabTarget,
    pub(super) style: TextCommandSurfaceStyle,
    pub(super) old_operations: Rc<RefCell<Vec<&'static str>>>,
    pub(super) reject_cancel: Rc<Cell<bool>>,
    pub(super) active_router: Rc<RefCell<Vec<&'static str>>>,
}

pub(super) fn preserving_drag_scenario() -> PreservingDragScenario {
    let target = TabStripTabTarget::from_opaque_bytes(b"preserved-drag-source");
    let old_operations = Rc::new(RefCell::new(Vec::new()));
    let reject_cancel = Rc::new(Cell::new(true));
    let active_router = Rc::new(RefCell::new(Vec::new()));
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let initial_lease = lease(
        1,
        &target,
        true,
        None,
        style.clone(),
        Rc::clone(&active_router),
        "old",
        Rc::clone(&old_operations),
        Rc::clone(&reject_cancel),
    );
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(initial_lease)
        .expect("initial root");
    let context = egui::Context::default();
    context.enable_accesskit();
    start_drag(&context, &mut root);
    PreservingDragScenario {
        root,
        context,
        target,
        style,
        old_operations,
        reject_cancel,
        active_router,
    }
}

pub(super) fn lease(
    revision: u64,
    target: &TabStripTabTarget,
    draggable: bool,
    replacement_body: Option<&str>,
    style: TextCommandSurfaceStyle,
    active_router: Rc<RefCell<Vec<&'static str>>>,
    router_event: &'static str,
    operations: Rc<RefCell<Vec<&'static str>>>,
    reject_cancel: Rc<Cell<bool>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let mut projected = presentation();
    if let Some(body) = replacement_body {
        projected.text.value = body.to_owned();
    }
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"preserving-drag-root",
        projected,
        style,
    )
    .expect("test projection token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, move |_context| {
        active_router.borrow_mut().push(router_event);
        Ok(None)
    })
    .with_tab_strip(
        TabStripProjectionLease::new(tab_projection(revision, target, draggable))
            .with_proposal_port(RecordingPort {
                operations,
                reject_cancel,
            }),
    )
}

pub(super) fn start_drag(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot) {
    let source = source_center(context, root);
    let press = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(source),
            egui::Event::PointerButton {
                pos: source,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..egui::RawInput::default()
    };
    render_root(context, root, press);
    let move_input = egui::RawInput {
        events: vec![egui::Event::PointerMoved(source + egui::vec2(48.0, 0.0))],
        ..egui::RawInput::default()
    };
    render_root(context, root, move_input);
}

pub(super) fn assert_rejected_sync_preserves_old_root(
    root: &mut EguiTextCommandSurfaceHostRoot,
    invalid: EguiTextCommandSurfaceHostProjectionLease,
    body_before: &str,
    old_operations: &Rc<RefCell<Vec<&'static str>>>,
    new_operations: &Rc<RefCell<Vec<&'static str>>>,
    context: &egui::Context,
    active_router: &Rc<RefCell<Vec<&'static str>>>,
) {
    assert!(
        root.synchronize_with_lease_preserving_state(invalid)
            .is_err()
    );
    assert_eq!(root.process.presentation_revision(), 1);
    assert_eq!(
        root.process
            .root
            .selection_surface()
            .state()
            .text_area
            .value,
        body_before
    );
    assert_eq!(old_operations.borrow().as_slice(), ["start"]);
    assert!(new_operations.borrow().is_empty());
    let old_frame = render_root(context, root, egui::RawInput::default());
    old_frame
        .forward_events_once(&mut NoopForwarder)
        .expect("old router frame");
    assert_eq!(active_router.borrow().last().copied(), Some("old"));
}

pub(super) fn assert_retry_replaces_root(
    root: &mut EguiTextCommandSurfaceHostRoot,
    retry: EguiTextCommandSurfaceHostProjectionLease,
    body_before: &str,
    old_operations: &Rc<RefCell<Vec<&'static str>>>,
    context: &egui::Context,
    active_router: &Rc<RefCell<Vec<&'static str>>>,
) {
    root.synchronize_with_lease_preserving_state(retry)
        .expect("retry should replace the lease after cancel succeeds");
    assert_eq!(root.process.presentation_revision(), 2);
    assert_eq!(
        root.process
            .root
            .selection_surface()
            .state()
            .text_area
            .value,
        body_before
    );
    assert_eq!(old_operations.borrow().as_slice(), ["start", "cancel"]);
    let new_frame = render_root(context, root, egui::RawInput::default());
    new_frame
        .forward_events_once(&mut NoopForwarder)
        .expect("new router frame");
    assert_eq!(active_router.borrow().last().copied(), Some("retry"));
}
