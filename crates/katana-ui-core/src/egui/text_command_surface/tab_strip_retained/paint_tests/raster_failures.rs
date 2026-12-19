use super::*;

const RASTER_FAILURE_VIEWPORT_WIDTH_PX: f32 = 480.0;

const RASTER_FAILURE_VIEWPORT_HEIGHT_PX: f32 = 40.0;

const OVERSIZED_LABEL_LENGTH: usize = 2048;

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

#[path = "raster_failures/group_render_tab.rs"]
mod group_render_tab;
use group_render_tab::{render_icon_frame, trailing_svg_tab};
