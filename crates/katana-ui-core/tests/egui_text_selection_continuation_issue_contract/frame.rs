use super::*;

impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        self.0 += 1;
        Ok(())
    }
}

impl Fixture {
    pub(super) fn new(source: &str) -> Self {
        let surface = TextSurface::new(TextSurfaceProps::new(
            TextArea::new("selection-fixture").value(source),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, 1280, 720),
        ));
        let presentation = EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: Some(EguiTextCommandSurfaceFloatingPresentation {
                toolbar: CommandChromeToolbarPresentation {
                    actions: vec![CommandChromeAction::new("format", "Format")],
                    groups: Vec::new(),
                    display_mode: CommandChromeDisplayMode::LabelOnly,
                    density: Default::default(),
                    overflow_strategy: Default::default(),
                },
                visibility: FloatingCommandToolbarVisibility::Visible,
            }),
            search: None,
            context_menu: None,
        };
        let selection = Rc::new(Cell::new((source.len(), source.len())));
        let changes = Rc::new(Cell::new(0));
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(Self::lease(
                1,
                &presentation,
                Rc::clone(&selection),
                Rc::clone(&changes),
            ))
            .expect("root");
        Self {
            root,
            presentation,
            selection,
            changes,
            revision: 1,
        }
    }

    pub(super) fn lease(
        revision: u64,
        presentation: &EguiTextCommandSurfacePresentation,
        selection: Rc<Cell<(usize, usize)>>,
        changes: Rc<Cell<usize>>,
    ) -> EguiTextCommandSurfaceHostProjectionLease {
        let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            b"continuation-root",
            presentation.clone(),
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token");
        EguiTextCommandSurfaceHostProjectionLease::new(
            token,
            move |context: KucRootEventBatchContext| {
                for event in context.text_events() {
                    match event {
                        TextSurfaceEvent::SelectionChanged {
                            selection_start,
                            selection_end,
                        } => selection.set((*selection_start, *selection_end)),
                        TextSurfaceEvent::TextArea(
                            katana_ui_core::atom::TextAreaEvent::Change(_),
                        ) => changes.set(changes.get() + 1),
                        _ => {}
                    }
                }
                Ok(None)
            },
        )
    }

    pub(super) fn synchronize(&mut self) {
        self.revision += 1;
        let (start, end) = self.selection.get();
        self.presentation.text.selection_start = start;
        self.presentation.text.selection_end = end;
        self.root
            .synchronize_with_lease(Self::lease(
                self.revision,
                &self.presentation,
                Rc::clone(&self.selection),
                Rc::clone(&self.changes),
            ))
            .expect("synchronize");
    }

    pub(super) fn frame(
        &mut self,
        context: &egui::Context,
        input: egui::RawInput,
    ) -> EguiTextCommandSurfaceHostRootFrame {
        let mut result = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                ..input
            },
            |ui| result = Some(self.root.show(ui).expect("show")),
        );
        output.textures_delta.clear();
        let result = result.expect("frame");
        let mut forwarder = Forwarder(0);
        result.forward_events_once(&mut forwarder).expect("forward");
        assert_eq!(forwarder.0, 1);
        assert!(result.forward_events_once(&mut forwarder).is_err());
        result
    }
}

#[test]
fn full_root_selection_continuation_rejects_a_skipped_frame() {
    let context = egui::Context::default();
    let mut fixture = Fixture::new("ordinary text\n\nsecond line");
    let initial = fixture.frame(&context, Default::default());
    let mut continuation = initial
        .interaction_locator()
        .begin_text_selection()
        .expect("geometry");
    let mut input = egui::RawInput::default();
    continuation
        .apply_to_raw_input_once(&mut input)
        .expect("apply");
    fixture.frame(&context, input);
    let later = fixture.frame(&context, Default::default());
    assert!(matches!(
        continuation.advance(later.interaction_locator()),
        Err(KucTextSelectionContinuationError::FrameDiscontinuity)
    ));
}
