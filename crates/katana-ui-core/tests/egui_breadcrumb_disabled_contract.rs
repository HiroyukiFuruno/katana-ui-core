#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucOpaqueHostEffectError, KucRootEventBatchContext,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;
use katana_ui_core::render_model::UiTextSpan;
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);
const FOCUS_TRAVERSAL_LIMIT: usize = 40;

struct NavigationLog(Rc<RefCell<Vec<String>>>);

impl NavigationActionPort for NavigationLog {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

struct Forwarder;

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

fn presentation() -> EguiTextCommandSurfacePresentation {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("breadcrumb-disabled").value("breadcrumb contract"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

fn root(log: Rc<RefCell<Vec<String>>>) -> EguiTextCommandSurfaceHostRoot {
    let entries = vec![
        NavigationEntry::new("direct", "Direct", "direct breadcrumb")
            .target(NavigationTarget::new("direct-target")),
        NavigationEntry::new("parent", "Parent", "parent breadcrumb").child(
            NavigationEntry::new("branch", "Branch", "branch breadcrumb").child(
                NavigationEntry::new("leaf", "Leaf", "leaf breadcrumb")
                    .target(NavigationTarget::new("leaf-target")),
            ),
        ),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"breadcrumb-disabled-contract",
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_breadcrumb(BreadcrumbProjectionLease::new(entries, NavigationLog(log)));
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .expect("retained root")
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    record = Some(root.show(ui).expect("root frame"));
                });
            });
        },
    );
    full.textures_delta.clear();
    (record.expect("frame"), full)
}

fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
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

fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn has_label(full: &egui::FullOutput, label: &str) -> bool {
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

fn focus_then_discard_enter(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if context.memory(|memory| {
            memory
                .focused()
                .is_some_and(|focused| focused.accesskit_id() == id)
        }) {
            break;
        }
        frame(
            context,
            root,
            true,
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    assert!(context.memory(|memory| {
        memory
            .focused()
            .is_some_and(|focused| focused.accesskit_id() == id)
    }));
    discarded_frame(
        context,
        root,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    )
}

fn discarded_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    let mut record = None;
    let mut pass = 0;
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(true, |ui| {
                    record = Some(root.show(ui).expect("root frame"));
                });
            });
            if pass == 0 {
                ui.ctx()
                    .request_discard("breadcrumb keyboard navigation replay");
            }
            pass += 1;
        },
    );
    full.textures_delta.clear();
    assert_eq!(pass, 2);
    record.expect("final frame")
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

#[test]
fn discarded_keyboard_breadcrumb_leaf_forwards_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&initial, "parent breadcrumb"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("open parent");
    let (branch, _) = frame(
        &context,
        &mut root,
        true,
        vec![click(node(&opened_full, "branch breadcrumb"))],
    );
    branch
        .forward_events_once(&mut Forwarder)
        .expect("open branch");
    let (_, leaf_full) = frame(&context, &mut root, true, Vec::new());
    let selected =
        focus_then_discard_enter(&context, &mut root, node(&leaf_full, "leaf breadcrumb"));
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed leaf");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}
