use super::super::{TabStripIcon, TabStripLabelInteraction};

use super::*;

use crate::egui::text_command_surface::tab_strip_proposal_port::{
    TabStripProposal, TabStripProposalPort, TabStripProposalPortError,
};

use crate::egui::text_command_surface::{
    TabStripControlPresentation, TabStripCorrelation, TabStripProjection, TabStripProjectionLease,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

use crate::svg_raster::{UiSvgRasterConfig, UiSvgRasterizer};

use std::sync::Arc;

#[path = "label_paint_tests/rejected_proposals.rs"]
mod rejected_proposals;

#[test]
fn raster_icon_distinguishes_pin_and_close() {
    let mut state = build_state();
    let pin = state
        .raster_icon(
            TabStripIcon::Pin,
            RgbaColor::new(
                PRIMARY_TEXT_RGBA[0],
                PRIMARY_TEXT_RGBA[1],
                PRIMARY_TEXT_RGBA[2],
                PRIMARY_TEXT_RGBA[RGBA_ALPHA_INDEX],
            ),
        )
        .expect("pin icon raster should be available");
    let close = state
        .raster_icon(
            TabStripIcon::Close,
            RgbaColor::new(
                PRIMARY_TEXT_RGBA[0],
                PRIMARY_TEXT_RGBA[1],
                PRIMARY_TEXT_RGBA[2],
                PRIMARY_TEXT_RGBA[RGBA_ALPHA_INDEX],
            ),
        )
        .expect("close icon raster should be available");

    assert_ne!(pin.identity, close.identity);
    assert_eq!(pin.width, ICON_SIZE_PX);
    assert_eq!(close.width, ICON_SIZE_PX);
}

#[test]
fn trailing_control_propagates_real_svg_configuration_failure_after_valid_frame() {
    let mut state = build_state();
    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"svg-transition"),
        TabStripText::new("tab"),
    )
    .capabilities(TabStripTabCapabilities::new().closeable(true));
    let presentation =
        TabStripControlPresentation::new(TabStripText::new("close"), TabStripText::new("close"));
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(160.0, 36.0));
    render_trailing_frame(
        &context,
        &mut state,
        &tab,
        &presentation,
        bounds,
        "valid-trailing",
    )
    .expect("default SVG configuration should render the warm frame");

    state.svg_rasterizer = UiSvgRasterizer::new(UiSvgRasterConfig {
        cache_capacity: 1,
        max_dimension_px: ICON_SIZE_PX - 1,
    });
    assert!(matches!(
        render_trailing_frame(
            &context,
            &mut state,
            &tab,
            &presentation,
            bounds,
            "invalid-trailing"
        ),
        Err(TabStripRetainedError::Svg(
            crate::svg_raster::UiSvgRasterError::DimensionsExceedMaximum { .. }
        ))
    ));
}

fn render_trailing_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    tab: &TabStripTabDescriptor,
    presentation: &TabStripControlPresentation,
    bounds: egui::Rect,
    path: &str,
) -> Result<(), TabStripRetainedError> {
    let mut observed = Ok(());
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        observed = state.render_tab_trailing_control(
            ui,
            TabStripTrailingControl {
                tab,
                presentation,
                path: path.to_owned(),
            },
            &mut 0.0,
            bounds,
            &mut Vec::new(),
        );
    });
    output.textures_delta.clear();
    observed
}

#[path = "label_paint_tests/render_label_support.rs"]
mod render_label_support;

use render_label_support::render_label_once;

#[path = "label_paint_tests/render_label_tab.rs"]
mod render_label_tab;
use render_label_tab::build_state;
