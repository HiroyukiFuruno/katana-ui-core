use super::*;

#[test]
fn activated_popup_swatch_propagates_missing_proposal_port() {
    let mut state = activated_popup_swatch_state();
    let context = egui::Context::default();
    let initial =
        show_state(&context, context_input(Vec::new()), &mut state).expect("initial popup render");
    show_state(&context, context_input(Vec::new()), &mut state)
        .expect("popup layout should settle before pointer input");
    show_state(&context, context_input(Vec::new()), &mut state)
        .expect("popup layer should register before pointer input");
    let swatch = popup_swatch_center(&initial);
    assert!(
        context
            .layer_id_at(swatch)
            .is_some_and(|layer| layer.order == egui::Order::Foreground)
    );

    assert!(show_state(&context, swatch_pointer_input(swatch, true), &mut state).is_ok());
    assert!(matches!(
        show_state(&context, swatch_pointer_input(swatch, false), &mut state),
        Err(TabStripRetainedError::MissingPort)
    ));
}

#[test]
fn popup_rename_propagates_unavailable_emoji_raster_error() {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group"),
        TabStripText::new("⭐️"),
    )
    .popup(TabStripGroupPopupPresentation::new().rename_placeholder(TabStripText::new("Rename")));
    let mut state = state();
    let mut raster_config = PlatformTextRasterConfig::default();
    raster_config.emoji_candidates.clear();
    raster_config.emoji_candidate_sha256.clear();
    state.rename_adapter = EguiTextSurfaceAdapter::new(raster_config);

    let context = egui::Context::default();
    assert!(matches!(
        render_prefix_with_draft(
            &context,
            context_input(Vec::new()),
            &mut state,
            &group,
            Some(Box::new(TabStripRenameDraft::new("⭐️", "Rename"))),
        ),
        Err(TabStripRetainedError::TextSurface(
            EguiTextSurfaceError::Raster(PlatformTextRasterError::ColorEmojiUnavailable { .. })
        ))
    ));
}

pub(super) fn state() -> TabStripRetainedState {
    state_for_projection(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    ))
}

pub(super) fn activated_popup_swatch_state() -> TabStripRetainedState {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group"),
        TabStripText::new("group"),
    )
    .swatch(TabStripSwatchDescriptor::new(
        TabStripSwatchTarget::from_opaque_bytes(b"swatch"),
        RgbaColor::new(1, 2, SWATCH_COLOR_BLUE, SWATCH_COLOR_ALPHA),
    ))
    .capabilities(TabStripGroupCapabilities::new().recolorable(true))
    .popup(TabStripGroupPopupPresentation::new());
    let mut state = state_for_projection(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).group(group),
    );
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".into(),
        anchor: ANCHOR,
        submenu_path: Vec::new(),
        rename: None,
    };
    state
}

pub(super) fn popup_swatch_center(output: &TabStripRootOutput) -> egui::Pos2 {
    let bounds = output
        .overlay_paint_plan
        .as_ref()
        .and_then(|plan| {
            plan.operations
                .iter()
                .find_map(|operation| match operation.kind {
                    TabStripPaintOperationKind::Fill { bounds, .. }
                        if bounds.width == OVERLAY_SWATCH_SIZE_PX as u32
                            && bounds.height == OVERLAY_SWATCH_SIZE_PX as u32 =>
                    {
                        Some(bounds)
                    }
                    _ => None,
                })
        })
        .expect("popup swatch bounds");
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

pub(super) fn state_for_projection(projection: TabStripProjection) -> TabStripRetainedState {
    let config = crate::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    TabStripRetainedState::from_lease(TabStripProjectionLease::new(projection), catalog, config)
        .expect("state")
}

pub(super) fn context_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH_PX, SCREEN_HEIGHT_PX),
        )),
        ..egui::RawInput::default()
    }
}

pub(super) fn swatch_pointer_input(swatch: egui::Pos2, pressed: bool) -> egui::RawInput {
    context_input(vec![
        egui::Event::PointerMoved(swatch),
        pointer(swatch, pressed),
    ])
}

pub(super) fn show_state(
    context: &egui::Context,
    input: egui::RawInput,
    state: &mut TabStripRetainedState,
) -> Result<TabStripRootOutput, TabStripRetainedError> {
    let mut result = None;
    let mut output = context.run_ui(input, |ui| {
        result = Some(state.show(ui));
    });
    output.textures_delta.clear();
    result.expect("frame")
}

pub(super) fn pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
