use crate::egui::text_surface::{
    EguiTextSurfaceError, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use crate::molecule::structured::source_address_strip::SourceAddressSubmission;

use crate::render_model::UiRect;

use crate::theme::{FontFamily, FontToken};

use serde::{Deserialize, Serialize};

const RGBA_CHANNEL_COUNT: usize = 4;

const DEFAULT_FONT_SIZE: f32 = 14.0;

const DEFAULT_FONT_WEIGHT: u16 = 400;

const DEFAULT_INPUT_LINE_HEIGHT_PX: f32 = 20.0;

const DEFAULT_LIGHT_RGBA: [u8; RGBA_CHANNEL_COUNT] = [220, 220, 220, 255];

const DEFAULT_BACKGROUND_RGBA: [u8; RGBA_CHANNEL_COUNT] = [30, 30, 30, 255];

const DEFAULT_SELECTION_RGBA: [u8; RGBA_CHANNEL_COUNT] = [70, 100, 140, 180];

const DEFAULT_BUTTON_RGBA: [u8; RGBA_CHANNEL_COUNT] = [55, 55, 55, 255];

const DEFAULT_DISABLED_BUTTON_RGBA: [u8; RGBA_CHANNEL_COUNT] = [35, 35, 35, 255];

const DEFAULT_BUTTON_PADDING_PX: u32 = 8;

const DEFAULT_INPUT_WIDTH_PX: u32 = 260;

const DEFAULT_INPUT_HEIGHT_PX: u32 = 28;

#[derive(Debug)]
pub enum EguiSourceAddressStripError {
    TextSurface(EguiTextSurfaceError),
    Raster(crate::text_raster::PlatformTextRasterError),
    FrameNotProduced,
    PaintPlanNotProduced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAddressLabelRasterEvidence {
    pub label_fingerprint: String,
    pub width: u32,
    pub height: u32,
    pub chromatic_pixel_count: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAddressPaintTexture {
    pub identity: String,
    pub width: u32,
    pub height: u32,
    pub rgba_pixels: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceAddressPaintOperationKind {
    Input(crate::egui::text_surface::TextSurfacePaintOperationKind),
    Fill {
        bounds: UiRect,
        color_rgba: [u8; RGBA_CHANNEL_COUNT],
    },
    Texture {
        bounds: UiRect,
        texture: SourceAddressPaintTexture,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAddressPaintOperation {
    pub clip_bounds: UiRect,
    pub kind: SourceAddressPaintOperationKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAddressPaintPlan {
    pub surface_bounds: UiRect,
    pub operations: Vec<SourceAddressPaintOperation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceAddressRasterEvidenceReceipt {
    pub(super) input_paint_plan_hash: String,
    pub(super) input_has_text_texture: bool,
    pub(super) label_rasters: Vec<SourceAddressLabelRasterEvidence>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceAddressRenderStyle {
    pub input_raster: TextSurfaceRasterStyle,
    pub input_paint: TextSurfacePaintStyle,
    pub label_font: FontToken,
    pub label_color_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub button_background_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub button_disabled_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub button_padding_px: u32,
    pub input_width_px: u32,
    pub input_height_px: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAddressFrameEventClass {
    DraftChanged,
    EnabledChanged,
    Focused,
    Blurred,
    HistoryOpened,
    HistoryClosed,
    CandidatesOpened,
    CandidatesClosed,
    HistorySelected,
    CandidateSelected,
    Submitted,
}

pub trait SourceAddressSubmissionForwarder {
    type Error;
    fn forward_submission(
        &mut self,
        submission: SourceAddressSubmission,
    ) -> Result<(), Self::Error>;
}

pub struct EguiSourceAddressStripOutput {
    pub(crate) event_classes: Vec<SourceAddressFrameEventClass>,
    pub(crate) submissions: Vec<SourceAddressSubmission>,
}

#[cfg(test)]
#[path = "types/tests.rs"]
mod tests;

#[path = "types/address_source_egui.rs"]
mod address_source_egui;
