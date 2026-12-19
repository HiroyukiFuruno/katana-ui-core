use super::*;

pub(super) fn open_query_dialog(revision: u64) -> SelectionDialogProjectionLease {
    let target = KucDialogTarget::from_opaque_bytes(b"all");
    SelectionDialogProjectionLease::new(
        revision,
        "Query",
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
    .expect("open query dialog")
}

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.0 = Some(transport);
        Ok(())
    }
}

#[test]
fn global_action_any_policy_remains_toggleable_while_selection_dialog_query_is_open() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, false, true, Rc::new(RefCell::new(Vec::new()))))
        .expect("retain global action root");
    root.synchronize_selection_dialog(open_query_dialog(1))
        .expect("attach query dialog");
    let _ = frame(&context, &mut root, Vec::new());

    for ime in [
        egui::ImeEvent::Preedit {
            text: "modal-preedit".into(),
            active_range_chars: None,
        },
        egui::ImeEvent::Commit("modal-commit".into()),
    ] {
        let (ime_frame, _) = frame(
            &context,
            &mut root,
            vec![
                egui::Event::Ime(ime),
                egui::Event::Key {
                    key: egui::Key::F,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                },
            ],
        );
        let mut ime_forwarder = Forwarder(None);
        root.forward_global_events_once(&ime_frame, &mut ime_forwarder)
            .expect("authorize modal IME frame");
        let mut ime_dispatcher = Dispatcher { seen: Vec::new() };
        ime_forwarder
            .0
            .take()
            .expect("captured modal IME transport")
            .dispatch_once(&mut ime_dispatcher)
            .expect("dispatch modal IME frame");
        assert!(
            ime_dispatcher.seen.is_empty(),
            "modal IME input suppresses the shortcut"
        );
    }

    let (modal, _) = frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
    );
    let mut forwarder = Forwarder(None);
    root.forward_global_events_once(&modal, &mut forwarder)
        .expect("authorize modal toggle");
    let mut dispatcher = Dispatcher { seen: Vec::new() };
    forwarder
        .0
        .take()
        .expect("captured modal toggle transport")
        .dispatch_once(&mut dispatcher)
        .expect("dispatch modal toggle");
    assert_eq!(
        dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );

    // The host consumes the authenticated event and projects the dialog closed.
    root.synchronize_selection_dialog(open_query_dialog(2).open(false))
        .expect("project query dialog closed");
    let (closed, _) = frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        }],
    );
    let mut closed_forwarder = Forwarder(None);
    root.forward_global_events_once(&closed, &mut closed_forwarder)
        .expect("authorize post-close shortcut");
    let mut closed_dispatcher = Dispatcher { seen: Vec::new() };
    closed_forwarder
        .0
        .take()
        .expect("captured post-close transport")
        .dispatch_once(&mut closed_dispatcher)
        .expect("dispatch post-close shortcut");
    assert_eq!(
        closed_dispatcher.seen,
        vec![KucGlobalActionTarget::from_opaque_bytes(
            b"same-global-target"
        )]
    );
}
