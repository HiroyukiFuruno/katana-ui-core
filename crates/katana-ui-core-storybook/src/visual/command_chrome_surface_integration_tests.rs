use super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};

use super::super::text_surface_fixture::{
    paint_style as text_paint_style, raster_style as text_raster_style, text_surface_fixture,
};

use super::{
    CommandChromeSurfaceFixture, CommandChromeSurfaceFrame, command_chrome_surface_fixture,
    show_command_chrome,
};

use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, TextSurfacePaintOperationKind,
};

use katana_ui_core::interaction::placement::Rect;

use katana_ui_core::molecule::command_chrome::{
    FloatingCommandToolbarPresentation, FloatingCommandToolbarVisibility,
};

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_surface::{TextSurface, TextSurfacePresentation};

use std::io;

const STAR: &str = "⭐️";

const TEXT_SELECTION_END: usize = "一行目: 日本語 ⭐️".len();

const RGBA_CHANNELS: usize = 4;

const ALPHA_CHANNEL: usize = 3;

#[derive(Debug, PartialEq, Eq)]
struct IntegratedArtifactFacts {
    canvas: UiRect,
    selection_anchor: UiRect,
    floating_panel_bounds: UiRect,
    text_record_hash: String,
    text_plan_hash: String,
    toolbar_record_hash: String,
    toolbar_plan_hash: String,
    floating_record_hash: String,
    floating_plan_hash: String,
    search_record_hash: String,
    search_plan_hash: String,
    composite_plan_hash: String,
    rgba_hash: String,
    colored_star_texture: bool,
    accesskit_labels: Vec<String>,
}

fn collect_integrated_facts(
    text: EguiTextSurfaceOutput,
    command_chrome: CommandChromeSurfaceFrame,
    selection_anchor: UiRect,
    actual_canvas: UiRect,
) -> Result<IntegratedArtifactFacts, io::Error> {
    let floating = command_chrome
        .floating
        .artifact
        .as_ref()
        .ok_or_else(|| io::Error::other("selection-anchored floating toolbar was absent"))?;
    let floating_panel_bounds = command_chrome
        .floating
        .record
        .as_ref()
        .ok_or_else(|| io::Error::other("selection-anchored floating record was absent"))?
        .panel_bounds;
    let plans = [
        ArtifactPaintPlanRef::TextSurface(&text.artifact.paint_plan),
        ArtifactPaintPlanRef::CommandChrome(&command_chrome.toolbar.artifact.paint_plan),
        ArtifactPaintPlanRef::CommandChrome(&floating.paint_plan),
        ArtifactPaintPlanRef::CommandChrome(&command_chrome.search.artifact.paint_plan),
    ];
    let composite = ArtifactCompositor::compose(ArtifactCompositeRequest {
        canvas: ArtifactCanvasBounds::new(actual_canvas),
        plans: &plans,
    })
    .map_err(adapter_error)?;
    Ok(IntegratedArtifactFacts {
        canvas: composite.canvas.ui_rect(),
        selection_anchor,
        floating_panel_bounds,
        text_record_hash: text.artifact.frame_record_hash,
        text_plan_hash: text.artifact.paint_plan_hash,
        toolbar_record_hash: command_chrome.toolbar.artifact.frame_record_hash,
        toolbar_plan_hash: command_chrome.toolbar.artifact.paint_plan_hash,
        floating_record_hash: floating.frame_record_hash.clone(),
        floating_plan_hash: floating.paint_plan_hash.clone(),
        search_record_hash: command_chrome.search.artifact.frame_record_hash,
        search_plan_hash: command_chrome.search.artifact.paint_plan_hash,
        composite_plan_hash: composite.paint_plan_hash,
        rgba_hash: composite.pixel_hash,
        colored_star_texture: text_plan_has_colored_star(&text.artifact.paint_plan),
        accesskit_labels: Vec::new(),
    })
}

fn text_plan_has_colored_star(
    plan: &katana_ui_core::egui::text_surface::TextSurfacePaintPlan,
) -> bool {
    plan.operations.iter().any(|operation| {
        let TextSurfacePaintOperationKind::Texture { texture, .. } = &operation.kind else {
            return false;
        };
        is_colored_star_texture(&texture.identity, &texture.rgba_pixels)
    })
}

fn is_colored_star_texture(identity: &str, pixels: &[u8]) -> bool {
    identity.contains(STAR)
        && pixels
            .as_chunks::<RGBA_CHANNELS>()
            .0
            .iter()
            .any(|rgba| rgba[ALPHA_CHANNEL] > 0 && (rgba[0] != rgba[1] || rgba[1] != rgba[2]))
}

#[path = "command_chrome_surface_integration_tests/integrated_actual_rect.rs"]
mod integrated_actual_rect;
use integrated_actual_rect::adapter_error;
