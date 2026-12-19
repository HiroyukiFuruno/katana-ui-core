use super::*;

impl KucRootEventBatchDispatcher for Host {
    type Error = String;
    fn dispatch_selection_dialog_events(
        &mut self,
        events: Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        self.operations
            .extend(events.into_iter().map(|event| event.operation));
        Ok(())
    }
    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), String> {
        self.text_changes
            .extend(events.into_iter().filter_map(|event| match event {
                TextSurfaceEvent::TextArea(katana_ui_core::atom::TextAreaEvent::Change(value)) => {
                    Some(value)
                }
                _ => None,
            }));
        Ok(())
    }
    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), String> {
        Ok(())
    }
    fn dispatch_context_menu_events(&mut self, _: Vec<ContextMenuEvent>) -> Result<(), String> {
        Ok(())
    }
}

impl KucRootEventBatchForwarder for Host {
    type Error = String;
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), String> {
        transport
            .dispatch_once(self)
            .map(|_| ())
            .map_err(|error| format!("{error:?}"))
    }
}

pub(super) fn target(value: u8) -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes([value])
}

pub(super) fn root() -> EguiTextCommandSurfaceHostRoot {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("dialog-body").value("本文⭐️"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 900, 640),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("dialog-body")),
        text: TextSurfacePresentation::from_props(surface.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"dialog-root",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("root")
}

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    host: &mut Host,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    context.enable_accesskit();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 640.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            result = Some(root.show(ui).expect("show"));
        },
    );
    output.textures_delta.clear();
    let result = result.expect("frame");
    result.forward_events_once(host).expect("forward");
    (result, output)
}

pub(super) fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec()
}

#[test]
fn host_override_and_close_reset_history_draft() {
    let context = egui::Context::default();
    let mut root = root();
    let mut host = Host::default();
    root.synchronize_selection_dialog(lease(1, projection("元")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    root.synchronize_selection_dialog(lease(2, projection("変更")))
        .unwrap();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert!(matches!(
        host.operations.last(),
        Some(SelectionDialogOperation::QueryHistoryNavigated {
            target: Some(_),
            ..
        })
    ));
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert!(
        matches!(host.operations.last(), Some(SelectionDialogOperation::QueryHistoryNavigated { target: None, value, .. }) if value == "変更")
    );
    frame(&context, &mut root, key(egui::Key::ArrowUp), &mut host);
    frame(&context, &mut root, key(egui::Key::Escape), &mut host);
    root.synchronize_selection_dialog(lease(3, projection("再開")))
        .unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, vec![], &mut host);
    }
    let before = host.operations.len();
    frame(&context, &mut root, key(egui::Key::ArrowDown), &mut host);
    assert_eq!(host.operations.len(), before);
}
