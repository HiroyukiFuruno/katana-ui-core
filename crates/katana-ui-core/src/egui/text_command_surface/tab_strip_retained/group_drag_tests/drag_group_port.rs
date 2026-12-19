use super::*;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        *self.proposals.borrow_mut() += 1;
        Ok(())
    }
}

#[test]
fn ongoing_group_drag_propagates_real_ghost_raster_failure_without_forwarding() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source-oversized-label");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                source.copy_for_route(),
                TabStripText::new("W".repeat(2048)),
            )
            .capabilities(TabStripGroupCapabilities::new().draggable(true)),
        );
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("retained state");
    let proposals = std::rc::Rc::new(RefCell::new(0));
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort {
        proposals: std::rc::Rc::clone(&proposals),
    }));
    state.group_drag = Some(super::super::super::TabStripGroupDragState {
        source,
        label: TabStripText::new("W".repeat(2048)),
        pointer: egui::pos2(20.0, 10.0),
    });
    let context = egui::Context::default();
    let strip = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 24.0));
    let mut operations = Vec::new();
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.resolve_group_drag(ui, strip, &mut operations));
    });
    output.textures_delta.clear();
    assert!(matches!(
        result,
        Some(Err(TabStripRetainedError::Raster(_)))
    ));
    assert!(state.group_drag.is_none());
    assert_eq!(
        *proposals.borrow(),
        0,
        "failed feedback must not forward a proposal"
    );
    assert!(operations.is_empty());
}

#[test]
fn ongoing_group_drag_finishes_on_pointer_release_when_response_disappears() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source-release");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(source.copy_for_route(), TabStripText::new("Source"))
                .capabilities(TabStripGroupCapabilities::new().draggable(true)),
        );
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("retained state");
    let proposals = std::rc::Rc::new(RefCell::new(0));
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort {
        proposals: std::rc::Rc::clone(&proposals),
    }));
    state.group_drag = Some(super::super::super::TabStripGroupDragState {
        source,
        label: TabStripText::new("Source"),
        pointer: egui::pos2(20.0, 10.0),
    });
    let context = egui::Context::default();
    let strip = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 24.0));
    let mut operations = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: egui::pos2(20.0, 10.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            state
                .resolve_group_drag(ui, strip, &mut operations)
                .expect("pointer release should cancel stale group drag");
        },
    );
    output.textures_delta.clear();
    assert_eq!(*proposals.borrow(), 1);
    assert!(state.group_drag.is_none());
}

#[test]
fn released_group_drag_propagates_missing_port_without_a_stale_drag() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source");
    let projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).group(
            TabStripGroupDescriptor::new(source.clone(), TabStripText::new("Source")),
        );
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("state");
    state.group_drag = Some(super::super::super::TabStripGroupDragState {
        source,
        label: TabStripText::new("Source"),
        pointer: egui::pos2(400.0, 400.0),
    });
    let context = egui::Context::default();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: egui::pos2(400.0, 400.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            result = Some(state.resolve_group_drag(
                ui,
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 24.0)),
                &mut Vec::new(),
            ));
        },
    );
    output.textures_delta.clear();
    assert!(matches!(
        result,
        Some(Err(TabStripRetainedError::MissingPort))
    ));
    assert!(state.group_drag.is_none());
}
