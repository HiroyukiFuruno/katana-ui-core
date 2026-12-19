use super::*;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let origin = proposal.origin();
        let correlation = proposal.correlation();
        self.0
            .lock()
            .unwrap()
            .push((correlation, proposal.into_operation(), origin));
        Ok(())
    }
}

pub(super) fn token(
    revision: u64,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("proposal-origin-full-root").value("本文"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"proposal-origin-full-root-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("proposal-origin-full-root-text")),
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

pub(super) fn projection(revision: u64) -> TabStripProjection {
    let tab = |target: &'static [u8], label: &'static str, selectable: bool, draggable: bool| {
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(target),
            TabStripText::new(label),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .selectable(selectable)
                .draggable(draggable),
        )
    };
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(
            format!("origin-correlation-{revision}").into_bytes(),
        ),
    )
    .tab(tab(b"body", "Body", true, true))
    .tab(tab(b"target", "Target", false, false))
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"group"),
            TabStripText::new("Group"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .collapsible(true)
                .closeable(true)
                .menu_available(true),
        )
        .popup(
            TabStripGroupPopupPresentation::new().entry(TabStripMenuEntry::action(
                TabStripText::new("Close group"),
                TabStripText::new("Close group"),
                TabStripMenuOperation::CloseGroup,
            )),
        ),
    )
    .capabilities(TabStripSurfaceCapabilities::new().tab_drop_at_end_available(true))
}

pub(super) fn mounted(
    revision: u64,
    recorded: OriginRecords,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(revision),
                |_| Ok(None),
            )
            .with_tab_strip(
                TabStripProjectionLease::new(projection(revision))
                    .with_proposal_port(RecordingPort(recorded)),
            ),
        )
        .unwrap()
}

#[test]
fn public_full_root_reports_tab_body_and_group_header_origins_with_target_and_correlation() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let mut root = mounted(1, Arc::clone(&recorded));
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, vec![click(&initial, "Body")]);
    let group = bounds(&frame(&context, &mut root, Vec::new()), "Group");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(group.center()),
            egui::Event::PointerButton {
                pos: group.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: group.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let records = recorded.lock().unwrap();
    assert!(records.iter().any(|(correlation, operation, origin)| {
        correlation == &TabStripCorrelation::from_opaque_bytes(b"origin-correlation-1")
            && matches!(operation, TabStripProposalOperation::SelectTab(target) if target == &TabStripTabTarget::from_opaque_bytes(b"body"))
            && *origin == Some(TabStripProposalOrigin::TabBody)
    }));
    assert!(records.iter().any(|(correlation, operation, origin)| {
        correlation == &TabStripCorrelation::from_opaque_bytes(b"origin-correlation-1")
            && matches!(operation, TabStripProposalOperation::SetGroupCollapsed { group, collapsed: true } if group == &TabStripGroupTarget::from_opaque_bytes(b"group"))
            && *origin == Some(TabStripProposalOrigin::GroupHeader)
    }));
}
