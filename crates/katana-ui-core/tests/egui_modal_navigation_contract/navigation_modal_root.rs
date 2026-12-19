use super::*;

impl NavigationActionPort for NavigationLog {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

pub(super) fn root(log: Rc<RefCell<Vec<String>>>) -> EguiTextCommandSurfaceHostRoot {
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

pub(super) fn click(id: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: id,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

pub(super) fn pointer_click(position: egui::Pos2) -> Vec<egui::Event> {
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

pub(super) fn modal_root(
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

pub(super) fn assert_no_navigation(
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
