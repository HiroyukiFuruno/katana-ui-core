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

pub(super) fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then_some(*id)
            })
        })
        .expect("current breadcrumb button")
}

pub(super) fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

pub(super) fn has_label(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

#[test]
fn disabled_parent_rejects_existing_leaf_accesskit_click_then_reenables_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let direct = node(&initial, "direct breadcrumb");

    let (disabled, _) = frame(&context, &mut root, false, vec![click(direct)]);
    disabled
        .forward_events_once(&mut Forwarder)
        .expect("disabled frame dispatches no navigation");
    assert!(log.borrow().is_empty());

    let (_, reenabled) = frame(&context, &mut root, true, Vec::new());
    let (selected, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&reenabled, "direct breadcrumb"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("enabled leaf dispatches");
    assert_eq!(&*log.borrow(), &["direct-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn disabled_parent_rejects_existing_branch_accesskit_click_then_reopens_and_submits_leaf() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let parent = node(&initial, "parent breadcrumb");

    let (disabled, disabled_full) = frame(&context, &mut root, false, vec![click(parent)]);
    disabled
        .forward_events_once(&mut Forwarder)
        .expect("disabled frame dispatches no navigation");
    assert!(log.borrow().is_empty());
    assert!(!has_label(&disabled_full, "branch breadcrumb"));

    let (_, reenabled) = frame(&context, &mut root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&reenabled, "parent breadcrumb"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("parent opens without a submission");
    assert!(log.borrow().is_empty());
    let (branch, branch_full) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&opened_full, "branch breadcrumb"))],
    );
    branch
        .forward_events_once(&mut Forwarder)
        .expect("branch opens without a submission");
    let (leaf, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&branch_full, "leaf breadcrumb"))],
    );
    leaf.forward_events_once(&mut Forwarder)
        .expect("enabled leaf dispatches");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
    assert!(leaf.forward_events_once(&mut Forwarder).is_err());
}
