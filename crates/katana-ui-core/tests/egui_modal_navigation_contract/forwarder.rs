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

pub(super) fn dialog(revision: u64) -> SelectionDialogProjectionLease {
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

pub(super) fn frame(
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

pub(super) fn node(full: &egui::FullOutput, label: &str) -> (egui::accesskit::NodeId, egui::Pos2) {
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

pub(super) fn focus(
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
