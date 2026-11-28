use super::*;

const RASTER_FAILURE_VIEWPORT_WIDTH_PX: f32 = 480.0;
const RASTER_FAILURE_VIEWPORT_HEIGHT_PX: f32 = 40.0;
const OVERSIZED_LABEL_LENGTH: usize = 2048;

#[test]
fn render_group_propagates_real_raster_failures_from_header_tab_and_nested_group() {
    let mut state = build_state();
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(
            RASTER_FAILURE_VIEWPORT_WIDTH_PX,
            RASTER_FAILURE_VIEWPORT_HEIGHT_PX,
        ),
    );

    let valid_group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"valid-group"),
        TabStripText::new("valid"),
    );
    render_group_frame(&context, &mut state, &valid_group, "valid-group", bounds)
        .expect("valid group should warm the real label raster route");

    let invalid_header = invalid_header_group();
    assert_group_raster_failure(
        &context,
        &mut state,
        &invalid_header,
        "invalid-header",
        bounds,
    );

    let invalid_tab = invalid_tab_group();
    assert_group_raster_failure(
        &context,
        &mut state,
        &invalid_tab,
        "invalid-tab-parent",
        bounds,
    );

    let invalid_nested_group = invalid_nested_group();
    assert_group_raster_failure(
        &context,
        &mut state,
        &invalid_nested_group,
        "invalid-group-parent",
        bounds,
    );
}

fn invalid_header_group() -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-header"),
        TabStripText::new("W".repeat(OVERSIZED_LABEL_LENGTH)),
    )
}

fn invalid_tab_group() -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-tab-parent"),
        TabStripText::new("parent"),
    )
    .tab(TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"invalid-child-tab"),
        TabStripText::new("W".repeat(OVERSIZED_LABEL_LENGTH)),
    ))
}

fn invalid_nested_group() -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-group-parent"),
        TabStripText::new("parent"),
    )
    .group(TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-child-group"),
        TabStripText::new("W".repeat(OVERSIZED_LABEL_LENGTH)),
    ))
}

fn assert_group_raster_failure(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    group: &TabStripGroupDescriptor,
    path: &str,
    bounds: egui::Rect,
) {
    assert!(matches!(
        render_group_frame(context, state, group, path, bounds),
        Err(TabStripRetainedError::Raster(_))
    ));
}

fn render_group_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    group: &TabStripGroupDescriptor,
    path: &str,
    bounds: egui::Rect,
) -> Result<(), TabStripRetainedError> {
    let mut result = Ok(());
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = state.render_group(
            ui,
            group,
            path.to_owned(),
            &mut 0.0,
            bounds,
            &mut Vec::new(),
            &mut false,
        );
    });
    output.textures_delta.clear();
    result
}

#[test]
fn icon_control_propagates_real_svg_configuration_failure_after_valid_frame() {
    let mut state = build_state();
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(ICON_TEST_BOUNDS_WIDTH_PX, RASTER_FAILURE_VIEWPORT_HEIGHT_PX),
    );
    let presentation = crate::egui::text_command_surface::TabStripControlPresentation::new(
        TabStripText::new("next"),
        TabStripText::new("next"),
    );
    render_icon_frame(&context, &mut state, &presentation, bounds, "valid-icon")
        .expect("default SVG configuration should render the warm frame");

    state.svg_rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 1,
        max_dimension_px: ICON_SIZE_PX - 1,
    });
    assert!(matches!(
        render_icon_frame(&context, &mut state, &presentation, bounds, "invalid-icon"),
        Err(TabStripRetainedError::Svg(
            crate::svg_raster::UiSvgRasterError::DimensionsExceedMaximum { .. }
        ))
    ));
}

fn render_icon_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    presentation: &crate::egui::text_command_surface::TabStripControlPresentation,
    bounds: egui::Rect,
    path: &str,
) -> Result<(), TabStripRetainedError> {
    let mut result = Ok(());
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = state.render_icon_control(
            ui,
            TabStripIconControl {
                icon: TabStripIcon::Next,
                presentation,
                enabled: true,
                path,
            },
            &mut 0.0,
            bounds,
            &mut Vec::new(),
        );
    });
    output.textures_delta.clear();
    result
}

#[test]
fn render_tab_propagates_real_trailing_svg_failure_after_valid_frame() {
    let mut state = build_state();
    let tab = trailing_svg_tab();
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(220.0, RASTER_FAILURE_VIEWPORT_HEIGHT_PX),
    );
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .render_tab(
                ui,
                &tab,
                "valid-trailing-tab".to_owned(),
                &mut 0.0,
                bounds,
                &mut Vec::new(),
                &mut false,
            )
            .expect("default SVG configuration should render the warm frame");
    });
    output.textures_delta.clear();

    state.svg_rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 1,
        max_dimension_px: ICON_SIZE_PX - 1,
    });
    let mut observed = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        observed = Some(state.render_tab(
            ui,
            &tab,
            "invalid-trailing-tab".to_owned(),
            &mut 0.0,
            bounds,
            &mut Vec::new(),
            &mut false,
        ));
    });
    output.textures_delta.clear();

    assert!(matches!(
        observed.expect("invalid SVG frame should execute the tab"),
        Err(TabStripRetainedError::Svg(
            crate::svg_raster::UiSvgRasterError::DimensionsExceedMaximum { .. }
        ))
    ));
}

fn trailing_svg_tab() -> TabStripTabDescriptor {
    TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"trailing-svg"),
        TabStripText::new("tab"),
    )
    .capabilities(TabStripTabCapabilities::new().closeable(true))
    .trailing_control(
        crate::egui::text_command_surface::TabStripControlPresentation::new(
            TabStripText::new("close"),
            TabStripText::new("close"),
        ),
    )
}
