const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(900.0, 600.0);

use super::*;
use crate::egui::text_command_surface::root::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};
use crate::egui::text_command_surface::{
    BreadcrumbProjectionLease, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::molecule::selection::ContextMenuEvent;
use crate::text_surface::TextSurfaceEvent;
use std::{cell::RefCell, rc::Rc};

pub(super) struct Port(pub(super) Rc<RefCell<Vec<String>>>);
impl NavigationActionPort for Port {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}
struct Dispatcher;
impl KucRootEventBatchDispatcher for Dispatcher {
    type Error = ();
    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_floating_events(&mut self, _: Vec<FloatingCommandToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(&mut self, _: Vec<ContextMenuEvent>) -> Result<(), ()> {
        Ok(())
    }
}
pub(super) struct Forwarder;
impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport
            .dispatch_once(&mut Dispatcher)
            .map(|_| ())
            .map_err(|_| ())
    }
}

pub(super) fn lease(
    revision: u64,
    log: Rc<RefCell<Vec<String>>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let entries = vec![
        NavigationEntry::new("passive", "passive", "passive crumb"),
        NavigationEntry::new("direct", "direct", "direct crumb")
            .target(NavigationTarget::new("opaque-direct")),
        NavigationEntry::new("parent", "parent", "parent crumb").child(
            NavigationEntry::new("nested", "nested", "nested menu").child(
                NavigationEntry::new("leaf", "leaf", "select opaque leaf")
                    .target(NavigationTarget::new("opaque-target")),
            ),
        ),
    ];
    EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            b"navigation-root",
            presentation(),
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token"),
        |_| Ok(None),
    )
    .with_breadcrumb(BreadcrumbProjectionLease::new(entries, Port(log)))
}

pub(super) fn frame(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    frame_at(ctx, root, events, None)
}

pub(super) fn frame_at(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    time: Option<f64>,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    let mut record = None;
    ctx.enable_accesskit();
    let mut full = ctx.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_VIEWPORT_SIZE,
            )),
            events,
            time,
            ..Default::default()
        },
        |ui| {
            record = Some(root.show(ui).expect("root frame"));
        },
    );
    full.textures_delta.clear();
    (record.expect("frame"), full)
}

fn click_ax(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    let id = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX tree")
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label))
        .expect("named AX node")
        .0;
    frame(
        ctx,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_node: id,
                data: None,
                target_tree: egui::accesskit::TreeId::ROOT,
            },
        )],
    )
}

#[test]
fn public_retained_root_nested_breadcrumb_dispatches_leaf_once_and_rejects_old_projection() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, log.clone()))
        .expect("root");
    let ctx = egui::Context::default();
    let (_, full) = frame(&ctx, &mut root, vec![]);
    let (_, full) = click_ax(&ctx, &mut root, &full, "parent crumb");
    assert!(log.borrow().is_empty());
    let (_, full) = click_ax(&ctx, &mut root, &full, "nested menu");
    let (selected, _) = click_ax(&ctx, &mut root, &full, "select opaque leaf");
    assert!(log.borrow().is_empty());
    selected
        .forward_events_once(&mut Forwarder)
        .expect("deliver once");
    assert_eq!(&*log.borrow(), &["opaque-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
    let (_, full) = frame(&ctx, &mut root, vec![]);
    let (_, full) = click_ax(&ctx, &mut root, &full, "parent crumb");
    let (_, full) = click_ax(&ctx, &mut root, &full, "nested menu");
    let (old, _) = click_ax(&ctx, &mut root, &full, "select opaque leaf");
    root.synchronize_with_lease(lease(2, log.clone()))
        .expect("replace projection");
    assert!(old.forward_events_once(&mut Forwarder).is_err());
    assert_eq!(log.borrow().len(), 1);
}
