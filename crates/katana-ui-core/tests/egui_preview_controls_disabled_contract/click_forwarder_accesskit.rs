use super::*;

impl KucRootEventBatchDispatcher for Forwarder {
    type Error = ();

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}

pub(super) fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

pub(super) fn primary_click(position: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn disabled_parent_rejects_preview_action_accesskit_click_then_reenables_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());

    let (disabled, _) = frame(
        &context,
        &mut root,
        false,
        vec![click(node(&initial, "run preview action"))],
    );
    disabled
        .forward_events_once(&mut Forwarder)
        .expect("disabled frame dispatches no action");
    assert!(log.borrow().is_empty());

    let (_, reenabled) = frame(&context, &mut root, true, Vec::new());
    let (selected, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&reenabled, "run preview action"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("enabled frame dispatches once");
    assert_eq!(&*log.borrow(), &["run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn disabled_parent_rejects_outline_accesskit_click_then_reopens_and_submits_leaf() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&initial, "show outline"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("opening outline emits no navigation");

    let (disabled, _) = frame(
        &context,
        &mut root,
        false,
        vec![click(node(&opened_full, "outline parent"))],
    );
    disabled
        .forward_events_once(&mut Forwarder)
        .expect("disabled frame dispatches no navigation");
    assert!(log.borrow().is_empty());

    let (_, reenabled) = frame(&context, &mut root, true, Vec::new());
    assert!(!has_label(&reenabled, "outline leaf"));
    let (expanded, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&reenabled, "outline parent"))],
    );
    expanded
        .forward_events_once(&mut Forwarder)
        .expect("parent expands without a submission");
    let (_, expanded_full) = frame(&context, &mut root, true, Vec::new());
    let (selected, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&expanded_full, "outline leaf"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("enabled leaf dispatches once");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
}
