use super::super::super::accessibility::publish_accesskit;

use super::super::super::artifact_model::{
    EguiTextSurfaceError, EguiTextSurfaceFrameRecord, EguiTextSurfaceOutput,
    TextSurfaceArtifactFrame, context_target_from_actual_input, publish_ime_output, ui_rect,
};

use super::super::super::controlled_focus::{focus_request_event, synchronize_focus_request};

use super::super::super::controlled_scroll::scroll_request_event;

use super::super::super::measurement::{
    placeholder_bounds, placeholder_raster_identity, raster_texture_bounds,
};

use super::super::super::model::{
    EguiTextSurfaceAdapter, EguiTextSurfaceInputPolicy, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

use super::super::super::paint::{PaintLayers, build_paint_plan};

use super::super::super::raster::rasterize_placeholder;

use super::{OutputState, RenderContext};

use crate::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequestResult, TextSurfaceScrollRequestResult,
};

#[path = "output/context.rs"]
mod context;

#[path = "output/output_evidence_record.rs"]
mod output_evidence_record;
