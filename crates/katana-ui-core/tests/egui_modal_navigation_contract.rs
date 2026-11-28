#![cfg(feature = "egui")]

use std::{cell::RefCell, rc::Rc};

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucDialogControls, KucDialogTarget,
    KucOpaqueHostEffectError, KucRootEventBatchContext, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget, PreviewControlsProjectionLease, PreviewOperation, SearchResultMode,
    SearchResultProjection, SelectionDialogProjection, SelectionDialogProjectionLease,
    TextCommandSurfaceStyle,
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
        TextArea::new("modal-navigation").value("modal navigation contract"),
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
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"modal-navigation",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let preview = PreviewControlsProjectionLease::new(
        vec![
            PreviewOperation::new("preview", "Preview", "preview action")
                .action(NavigationTarget::new("preview-target")),
        ],
        NavigationLog(Rc::clone(&log)),
    );
    let breadcrumb = BreadcrumbProjectionLease::new(
        vec![
            NavigationEntry::new("leaf", "Leaf", "breadcrumb leaf")
                .target(NavigationTarget::new("breadcrumb-target")),
        ],
        NavigationLog(log),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            EguiTextCommandSurfaceHostProjectionLease::new(
                token,
                |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
            )
            .with_breadcrumb(breadcrumb)
            .with_editor_viewport(
                katana_ui_core::egui::text_command_surface::EditorViewportProjectionLease::new(
                    UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
                )
                .with_controls(preview),
            ),
        )
        .expect("retained root")
}

fn dialog(revision: u64) -> SelectionDialogProjectionLease {
    let target = KucDialogTarget::from_opaque_bytes(b"all");
    SelectionDialogProjectionLease::new(
        revision,
        "Modal",
        KucDialogControls {
            cancel: "Cancel".into(),
            select: "Select".into(),
            search: "Search".into(),
            include: "Include".into(),
            exclude: "Exclude".into(),
            clear_history: "Clear".into(),
            delete_history: "Delete".into(),
            empty: "Empty".into(),
        },
        SelectionDialogProjection::Search(SearchResultProjection {
            active_mode: target.clone(),
            modes: vec![SearchResultMode {
                target,
                label: "All".into(),
                query: String::new(),
                include: None,
                exclude: None,
                options: Vec::new(),
                history: Vec::new(),
                results: Vec::new(),
                searched: false,
            }],
        }),
    )
    .expect("dialog")
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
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
                record = Some(root.show(ui).expect("root frame"));
            });
        },
    );
    full.textures_delta.clear();
    (record.expect("frame"), full)
}

fn node(full: &egui::FullOutput, label: &str) -> (egui::accesskit::NodeId, egui::Pos2) {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.label() == Some(label)).then(|| {
                    node.bounds().map(|bounds| {
                        (
                            *id,
                            egui::pos2(
                                (bounds.x0 + bounds.x1) as f32 / 2.0,
                                (bounds.y0 + bounds.y1) as f32 / 2.0,
                            ),
                        )
                    })
                })
            })
        })
        .flatten()
        .expect("navigation node")
}

fn click(id: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: id,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn pointer_click(position: egui::Pos2) -> Vec<egui::Event> {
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

fn focus(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
) {
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if context.memory(|memory| {
            memory
                .focused()
                .is_some_and(|focused| focused.accesskit_id() == id)
        }) {
            break;
        }
        let _ = frame(
            context,
            root,
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
}

fn modal_root(
    log: Rc<RefCell<Vec<String>>>,
) -> (
    egui::Context,
    EguiTextCommandSurfaceHostRoot,
    egui::FullOutput,
) {
    let context = egui::Context::default();
    let mut root = root(log);
    let (_, full) = frame(&context, &mut root, Vec::new());
    root.synchronize_selection_dialog(dialog(1))
        .expect("open dialog");
    (context, root, full)
}

fn assert_no_navigation(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    log: &Rc<RefCell<Vec<String>>>,
) {
    frame
        .forward_events_once(&mut Forwarder)
        .expect("forward modal frame");
    assert!(log.borrow().is_empty());
}

#[test]
fn modal_blocks_accesskit_and_pointer_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let (context, mut root, initial) = modal_root(Rc::clone(&log));
    let (preview, point) = node(&initial, "preview action");
    let (modal, _) = frame(&context, &mut root, vec![click(preview)]);
    assert_no_navigation(&modal, &log);
    let (modal, _) = frame(&context, &mut root, pointer_click(point));
    assert_no_navigation(&modal, &log);
}

#[test]
fn modal_blocks_keyboard_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let context = egui::Context::default();
    let mut root = root(Rc::clone(&log));
    let (_, initial) = frame(&context, &mut root, Vec::new());
    let (preview, _) = node(&initial, "preview action");
    focus(&context, &mut root, preview);
    root.synchronize_selection_dialog(dialog(1))
        .expect("open dialog");
    let (modal, _) = frame(&context, &mut root, vec![enter()]);
    assert_no_navigation(&modal, &log);
}

#[test]
fn closing_modal_restores_preview_and_breadcrumb_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let (context, mut root, _) = modal_root(Rc::clone(&log));
    root.synchronize_selection_dialog(dialog(2).open(false))
        .expect("close dialog");
    let (_, full) = frame(&context, &mut root, Vec::new());
    let (preview, _) = node(&full, "preview action");
    let (selected, _) = frame(&context, &mut root, vec![click(preview)]);
    selected
        .forward_events_once(&mut Forwarder)
        .expect("preview after close");
    let (_, full) = frame(&context, &mut root, Vec::new());
    let (breadcrumb, _) = node(&full, "breadcrumb leaf");
    let (selected, _) = frame(&context, &mut root, vec![click(breadcrumb)]);
    selected
        .forward_events_once(&mut Forwarder)
        .expect("breadcrumb after close");
    assert_eq!(&*log.borrow(), &["preview-target", "breadcrumb-target"]);
}
