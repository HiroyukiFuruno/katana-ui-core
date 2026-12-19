use super::model::{EguiTextSurfaceDrawLayer, TextSurfacePaintPlan, TextSurfaceRasterStyle};

use crate::render_model::{UiContextMenuAnchor, UiContextMenuRect, UiRect};

use crate::svg_raster::UiSvgRasterError;

use crate::text_raster::PlatformTextRaster;

use crate::text_raster::PlatformTextRasterError;

use crate::text_selection::UiTextSelectionRange;

use crate::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequestResult, TextSurfaceFrameRecord,
    TextSurfaceScrollRequestResult,
};

use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiTextSurfaceFrameRecord {
    pub frame: TextSurfaceFrameRecord,
    pub raster_identity: String,
    pub texture_bounds: UiRect,
    pub placeholder_raster_identity: Option<String>,
    pub placeholder_texture_bounds: Option<UiRect>,
    pub hit_target: String,
    pub layers: Vec<EguiTextSurfaceDrawLayer>,
    pub scroll_request: Option<TextSurfaceScrollRequestResult>,
    pub focus_request: Option<TextSurfaceFocusRequestResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceArtifactFrame {
    pub record: EguiTextSurfaceFrameRecord,
    pub paint_plan: TextSurfacePaintPlan,
    pub events: Vec<TextSurfaceEvent>,
    pub frame_record_hash: String,
    pub paint_plan_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EguiTextSurfaceOutput {
    pub record: EguiTextSurfaceFrameRecord,
    pub events: Vec<TextSurfaceEvent>,
    pub artifact: TextSurfaceArtifactFrame,
    /// Adapter-owned invocation fact. Consumers can pass it to the shared menu,
    /// but cannot provide or alter the underlying coordinates.
    pub context_target: Option<TextSurfaceContextTargetAnchor>,
    pub(crate) raster: PlatformTextRaster,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSurfaceContextTargetAnchor {
    pub(crate) anchor: UiContextMenuAnchor,
    pub selection: UiTextSelectionRange,
    pub viewport_bounds: UiRect,
}

pub(super) fn raster_identity(
    surface: &TextSurface,
    raster_style: &TextSurfaceRasterStyle,
) -> String {
    format!(
        "{}:{}:{:?}:{:?}:{raster_style:?}",
        surface.state().text_area.state_id.as_str(),
        surface.state().text_area.value,
        surface.state().text_area.selection,
        surface.state().text_area.composition,
    )
}

pub(super) fn context_target_from_actual_input(
    ui: &egui::Ui,
    response: &egui::Response,
    record: &EguiTextSurfaceFrameRecord,
) -> (Option<TextSurfaceContextTargetAnchor>, bool) {
    if !ui.is_enabled() || !response.enabled() {
        return (None, false);
    }
    let pointer_in_response = ui.rect_contains_pointer(response.rect);
    let pointer_target = ui.input(|input| {
        let pointer = &input.pointer;
        let position = pointer.interact_pos().or_else(|| pointer.latest_pos())?;
        ((pointer.secondary_clicked()
            || pointer.secondary_pressed()
            || pointer.secondary_released())
            && pointer_in_response
            && response.rect.contains(position))
        .then(|| {
            TextSurfaceContextTargetAnchor::pointer(
                position.x.round() as i32,
                position.y.round() as i32,
                record.frame.selection.range,
                record.frame.viewport_bounds,
            )
        })
    });
    let pointer_invoked = pointer_target.is_some();
    let keyboard_or_accesskit = keyboard_or_accesskit_context_requested(ui, response);
    let target = pointer_target.or_else(|| {
        keyboard_or_accesskit.then(|| {
            let selection = &record.frame.selection;
            TextSurfaceContextTargetAnchor::selection_or_caret(
                selection.range,
                selection.rects.first().copied().unwrap_or(selection.caret),
                record.frame.viewport_bounds,
            )
        })
    });
    (target, pointer_invoked)
}

fn keyboard_or_accesskit_context_requested(ui: &egui::Ui, response: &egui::Response) -> bool {
    let keyboard_has_focus = response.has_focus();
    ui.input(|input| {
        (keyboard_has_focus
            && input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::F10,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.shift
                )
            }))
            || input
                .has_accesskit_action_request(response.id, egui::accesskit::Action::ShowContextMenu)
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EguiTextSurfaceError {
    FrameNotProduced,
    Raster(PlatformTextRasterError),
    Svg(UiSvgRasterError),
    ArtifactSerialization(String),
}

#[cfg(test)]
#[path = "artifact_model_tests.rs"]
mod tests;

#[path = "artifact_model/surface_text_egui.rs"]
mod surface_text_egui;
#[cfg(test)]
use surface_text_egui::artifact_hash;
pub(super) use surface_text_egui::{publish_ime_output, ui_rect};
