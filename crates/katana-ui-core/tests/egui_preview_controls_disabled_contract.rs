#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucOpaqueHostEffectError, KucRootEventBatchContext, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget, PreviewControlsProjectionLease, PreviewOperation, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;
use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};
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

fn root(log: Rc<RefCell<Vec<String>>>) -> EguiTextCommandSurfaceHostRoot {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("preview-controls-disabled").value("preview controls contract"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let operations = vec![
        PreviewOperation::new("run", "Run", "run preview action")
            .action(NavigationTarget::new("run-target")),
        PreviewOperation::new("secondary", "Secondary", "secondary preview action")
            .action(NavigationTarget::new("run-target")),
        PreviewOperation::new("outline", "Outline", "show outline").outline(vec![
            NavigationEntry::new("parent", "Parent", "outline parent").child(
                NavigationEntry::new("leaf", "Leaf", "outline leaf")
                    .target(NavigationTarget::new("leaf-target")),
            ),
        ]),
    ];
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"preview-controls-disabled-contract",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    )
    .with_editor_viewport(
        katana_ui_core::egui::text_command_surface::EditorViewportProjectionLease::new(
            UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
        )
        .with_controls(PreviewControlsProjectionLease::new(
            operations,
            NavigationLog(log),
        )),
    );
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

fn foreign_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    egui::FullOutput,
) {
    let viewport = egui::ViewportId::from_hash_of("preview-controls-foreign-viewport");
    let mut input = egui::RawInput {
        viewport_id: viewport,
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
        events,
        ..Default::default()
    };
    input.viewports.insert(
        viewport,
        egui::ViewportInfo {
            parent: Some(egui::ViewportId::ROOT),
            ..Default::default()
        },
    );
    context.enable_accesskit();
    let mut record = None;
    let mut full = context.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(true, |ui| {
                record = Some(root.show(ui).expect("foreign root frame"));
            });
        });
    });
    full.textures_delta.clear();
    (record.expect("foreign frame"), full)
}

fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("current preview control node")
}

fn node_center(full: &egui::FullOutput, label: &str) -> egui::Pos2 {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label)).then(|| {
                    node.bounds().map(|bounds| {
                        egui::pos2(
                            (bounds.x0 + bounds.x1) as f32 / 2.0,
                            (bounds.y0 + bounds.y1) as f32 / 2.0,
                        )
                    })
                })
            })
        })
        .flatten()
        .expect("current preview control bounds")
}

fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn primary_click(position: egui::Pos2) -> Vec<egui::Event> {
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

fn enter() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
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
    focus_then_discard(context, root, id, vec![enter()])
}

fn focus_then_discard(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
    events: Vec<egui::Event>,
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
    discarded_frame(context, root, events)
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
                    .request_discard("preview keyboard navigation replay");
            }
            pass += 1;
        },
    );
    full.textures_delta.clear();
    assert_eq!(pass, 2);
    record.expect("final frame")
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

#[test]
fn discarded_keyboard_preview_and_outline_navigation_forward_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut preview_root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut preview_root, true, Vec::new());
    let selected = focus_then_discard_enter(
        &context,
        &mut preview_root,
        node(&initial, "run preview action"),
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed preview");
    assert_eq!(&*log.borrow(), &["run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut outline_root = root(Rc::clone(&log));
    let (_, initial) = frame(&context, &mut outline_root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut outline_root,
        true,
        vec![click(node(&initial, "show outline"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("open outline");
    let (expanded, _) = frame(
        &context,
        &mut outline_root,
        true,
        vec![click(node(&opened_full, "outline parent"))],
    );
    expanded
        .forward_events_once(&mut Forwarder)
        .expect("expand outline");
    let (_, leaf_full) = frame(&context, &mut outline_root, true, Vec::new());
    let selected = focus_then_discard_enter(
        &context,
        &mut outline_root,
        node(&leaf_full, "outline leaf"),
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed outline");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
}

#[test]
fn discarded_keyboard_and_accesskit_navigation_forward_each_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let selected = focus_then_discard(
        &context,
        &mut root,
        node(&initial, "run preview action"),
        vec![enter(), click(node(&initial, "secondary preview action"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("mixed replay");
    assert_eq!(&*log.borrow(), &["run-target", "run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn discarded_keyboard_and_pointer_navigation_forward_each_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut root, true, Vec::new());
    let (_, focused) = frame(&context, &mut root, true, Vec::new());
    let mut events = vec![enter()];
    events.extend(primary_click(node_center(
        &focused,
        "secondary preview action",
    )));
    let selected = focus_then_discard(
        &context,
        &mut root,
        node(&initial, "run preview action"),
        events,
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("mixed replay");
    assert_eq!(&*log.borrow(), &["run-target", "run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());
}

#[test]
fn coverage_regression_foreign_viewport_navigation_forwards_once_after_root_frame() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, foreign) = foreign_frame(&context, &mut root, Vec::new());
    let (selected, _) = foreign_frame(
        &context,
        &mut root,
        vec![click(node(&foreign, "run preview action"))],
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("foreign navigation");
    let _ = frame(&context, &mut root, true, Vec::new());
    let (normal, _) = foreign_frame(&context, &mut root, Vec::new());
    normal
        .forward_events_once(&mut Forwarder)
        .expect("foreign normal frame");
    assert_eq!(&*log.borrow(), &["run-target"]);
}
