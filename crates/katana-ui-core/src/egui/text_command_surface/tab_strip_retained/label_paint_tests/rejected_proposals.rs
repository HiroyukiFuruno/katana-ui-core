use super::*;

struct RejectingPort;

impl TabStripProposalPort for RejectingPort {
    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Err(TabStripProposalPortError::Rejected)
    }
}

#[test]
fn render_label_propagates_rejected_select_proposal() {
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"rejected-select"),
                TabStripText::new("select"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
    let mut state = build_rejecting_state(projection);
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(180.0, 40.0));
    let pointer = egui::pos2(12.0, 12.0);

    render_routable_label(&context, &mut state, bounds, pointer, true)
        .expect("press should only capture the selectable label");
    assert!(matches!(
        render_routable_label(&context, &mut state, bounds, pointer, false),
        Err(TabStripRetainedError::Port(
            TabStripProposalPortError::Rejected
        ))
    ));
}

#[test]
fn trailing_control_propagates_rejected_close_proposal() {
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .tab(closeable_tab());
    let mut state = build_rejecting_state(projection);
    let tab = closeable_tab();
    let presentation = TabStripControlPresentation::new(
        TabStripText::new("close"),
        TabStripText::new("close tab"),
    );
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(180.0, 40.0));
    let pointer = egui::pos2(12.0, 12.0);

    render_routable_trailing_control(
        &context,
        &mut state,
        &tab,
        &presentation,
        bounds,
        pointer,
        true,
    )
    .expect("press should only capture the trailing control");
    assert!(matches!(
        render_routable_trailing_control(
            &context,
            &mut state,
            &tab,
            &presentation,
            bounds,
            pointer,
            false,
        ),
        Err(TabStripRetainedError::Port(
            TabStripProposalPortError::Rejected
        ))
    ));
}

fn build_rejecting_state(projection: TabStripProjection) -> TabStripRetainedState {
    let config = crate::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection).with_proposal_port(RejectingPort),
        catalog,
        config,
    )
    .expect("tab strip retained state should be constructible")
}

fn closeable_tab() -> TabStripTabDescriptor {
    TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"rejected-close"),
        TabStripText::new("close"),
    )
    .capabilities(TabStripTabCapabilities::new().closeable(true))
    .trailing_control(TabStripControlPresentation::new(
        TabStripText::new("close"),
        TabStripText::new("close tab"),
    ))
}

fn render_routable_label(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    bounds: egui::Rect,
    pointer: egui::Pos2,
    pressed: bool,
) -> Result<(), TabStripRetainedError> {
    let text = TabStripText::new("select");
    let mut active_reveal_pending = false;
    let mut operations = Vec::new();
    let mut result = Ok(());
    let mut output = context.run_ui(
        egui::RawInput {
            events: pointer_event(pointer, pressed),
            screen_rect: Some(bounds),
            ..Default::default()
        },
        |ui| {
            result = state
                .render_label(
                    ui,
                    &mut operations,
                    TabStripLabelRenderRequest {
                        text: &text,
                        path: "root-tab-0-label".to_owned(),
                        x: 0.0,
                        bounds,
                        active: false,
                        active_reveal_pending: &mut active_reveal_pending,
                        interaction: TabStripLabelInteraction {
                            route_path: Some("root-tab-0-label".to_owned()),
                        },
                        draggable: false,
                        background_color: None,
                        marker_color: None,
                    },
                )
                .map(|_| ());
        },
    );
    output.textures_delta.clear();
    result
}

fn render_routable_trailing_control(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    tab: &TabStripTabDescriptor,
    presentation: &TabStripControlPresentation,
    bounds: egui::Rect,
    pointer: egui::Pos2,
    pressed: bool,
) -> Result<(), TabStripRetainedError> {
    let mut x = 0.0;
    let mut operations = Vec::new();
    let mut result = Ok(());
    let mut output = context.run_ui(
        egui::RawInput {
            events: pointer_event(pointer, pressed),
            screen_rect: Some(bounds),
            ..Default::default()
        },
        |ui| {
            result = state.render_tab_trailing_control(
                ui,
                TabStripTrailingControl {
                    tab,
                    presentation,
                    path: "root-tab-0-trailing".to_owned(),
                },
                &mut x,
                bounds,
                &mut operations,
            );
        },
    );
    output.textures_delta.clear();
    result
}

fn pointer_event(pointer: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pointer),
        egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}
