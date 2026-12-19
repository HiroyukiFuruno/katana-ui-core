use super::*;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.lock().unwrap().push(proposal.into_operation());
        Ok(())
    }
}

pub(super) fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("nearest-drop").value("本文"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"nearest-drop-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("nearest-drop-text")),
            text: TextSurfacePresentation::from_props(surface.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard().unwrap(),
    )
    .unwrap()
}

pub(super) fn projection() -> TabStripProjection {
    let tab = |id: &'static [u8], label: &str| {
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(id),
            TabStripText::new(label),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .draggable(true)
                .selectable(true),
        )
    };
    TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"nearest-correlation"),
    )
    .tab(tab(b"source", "Source tab with unequal width"))
    .tab(tab(b"middle", "B"))
    .tab(tab(b"right", "CCCCCCCC"))
    .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true))
    .drop_policy(TabStripDropPolicy::NearestGhostCenter)
}

pub(super) fn has_fill(output: &egui::FullOutput, rgba: [u8; 4]) -> bool {
    let expected = egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
    output
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, Shape::Rect(rect) if rect.fill == expected))
}

pub(super) fn run_drag(
    location: DropLocation,
    escape: bool,
) -> (egui::FullOutput, Vec<TabStripProposalOperation>) {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let lease = TabStripProjectionLease::new(projection())
        .with_proposal_port(RecordingPort(Arc::clone(&recorded)));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(lease),
        )
        .unwrap();
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Source tab with unequal width");
    let middle = bounds(&initial, "B");
    let right = bounds(&initial, "CCCCCCCC");
    let previous_boundary = (source.max.x + middle.min.x) / 2.0;
    let boundary = (middle.max.x + right.min.x) / 2.0;
    let pointer_x = match location {
        DropLocation::Start => source.min.x - 24.0,
        DropLocation::LeftOfBoundary => boundary - 4.0,
        DropLocation::RightOfBoundary => boundary + 4.0,
        DropLocation::Tie => (previous_boundary + boundary) / 2.0,
        DropLocation::End => right.max.x + 24.0,
    };
    let press = source.center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(press),
            egui::Event::PointerButton {
                pos: press,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let feedback = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(egui::pos2(pointer_x, press.y))],
    );
    assert!(
        has_fill(&feedback, GHOST_RGBA),
        "drag ghost must be painted"
    );
    assert!(
        has_fill(&feedback, INDICATOR_RGBA),
        "drop indicator must be painted"
    );
    if escape {
        frame(
            &context,
            &mut root,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    } else {
        frame(
            &context,
            &mut root,
            vec![egui::Event::PointerButton {
                pos: egui::pos2(pointer_x, press.y),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    (feedback, std::mem::take(&mut *recorded.lock().unwrap()))
}
