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

pub(super) fn controls() -> KucDialogControls {
    KucDialogControls {
        cancel: "取消".into(),
        select: "選択".into(),
        search: "検索".into(),
        include: "含める".into(),
        exclude: "除外".into(),
        clear_history: "履歴消去".into(),
        delete_history: "履歴削除".into(),
        empty: "結果なし".into(),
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

#[test]
fn unicode_ranges_preserve_logical_matches_and_expand_only_the_display() {
    let text = "⭐️が👩‍💻";
    let logical = vec![
        (3, 6),
        (9, 12),
        (16, 19),
        (0, 0),
        (text.len(), text.len()),
        (0, 6),
        (3, 6),
    ];
    let projected = SearchHighlightProjection::new(text, &logical).unwrap();
    assert_eq!(projected.logical_ranges(), logical);
    assert_eq!(
        projected.display_ranges(),
        &[(0, 6), (6, 12), (12, text.len()), (0, 6), (0, 6)]
    );
    assert!(
        SearchHighlightProjection::new("", &[(0, 0)])
            .unwrap()
            .display_ranges()
            .is_empty()
    );
    let split =
        SearchHighlightProjection::new("a⭐️b", &[(0, 1), (4, 7), (1, 4), (7, 8), (4, 4)]).unwrap();
    assert_eq!(
        split.logical_ranges(),
        &[(0, 1), (4, 7), (1, 4), (7, 8), (4, 4)]
    );
    assert_eq!(split.display_ranges(), &[(0, 1), (1, 7), (1, 7), (7, 8)]);
}
