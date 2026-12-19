use super::*;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        let origin = proposal.origin();
        self.0
            .lock()
            .unwrap()
            .push((proposal.into_operation(), origin));
        Ok(())
    }
}

pub(super) fn token()
-> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("proposal-origin").value("本文"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"proposal-origin-host",
        EguiTextCommandSurfacePresentation {
            text_state_id: Some(UiStateId::new("proposal-origin-text")),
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

#[test]
fn legacy_proposal_constructor_keeps_origin_absent() {
    let proposal = TabStripProposal::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"legacy"),
        TabStripProposalOperation::SelectPrevious,
    );
    assert_eq!(proposal.origin(), None);
}

#[test]
fn public_root_tags_close_context_menu_and_navigation_origins() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let lease = TabStripProjectionLease::new(projection())
        .with_proposal_port(RecordingPort(Arc::clone(&recorded)));
    let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(), |_| Ok(None))
            .with_tab_strip(lease),
    ).unwrap();
    let context = egui::Context::default();

    let initial = frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, vec![click(&initial, "Close tab")]);

    let tab_bounds = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == Role::Button && node.label() == Some("Tab"))
                .then(|| node.bounds())
                .flatten()
        })
        .expect("tab bounds");
    let menu = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(egui::pos2(
                tab_bounds.x0 as f32 + 8.0,
                tab_bounds.y0 as f32 + 8.0,
            )),
            egui::Event::PointerButton {
                pos: egui::pos2(tab_bounds.x0 as f32 + 8.0, tab_bounds.y0 as f32 + 8.0),
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: egui::pos2(tab_bounds.x0 as f32 + 8.0, tab_bounds.y0 as f32 + 8.0),
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let menu_bounds = menu
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some("Context close"))
                .then(|| node.bounds())
                .flatten()
        })
        .unwrap();
    let point = egui::pos2(
        (menu_bounds.x0 + menu_bounds.x1) as f32 / 2.0,
        (menu_bounds.y0 + menu_bounds.y1) as f32 / 2.0,
    );
    frame(&context, &mut root, Vec::new());
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );

    let navigation = frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, vec![click(&navigation, "Previous")]);

    let records = recorded.lock().unwrap();
    assert!(records.iter().any(|(operation, origin)| matches!(
        operation,
        TabStripProposalOperation::RequestClose(_)
    ) && *origin
        == Some(TabStripProposalOrigin::TrailingControl)));
    assert!(records.iter().any(|(operation, origin)| matches!(
        operation,
        TabStripProposalOperation::RequestClose(_)
    ) && *origin
        == Some(TabStripProposalOrigin::ContextMenu)));
    assert!(records.iter().any(|(operation, origin)| matches!(
        operation,
        TabStripProposalOperation::SelectPrevious
    ) && *origin
        == Some(TabStripProposalOrigin::Navigation)));
}
