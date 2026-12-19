use super::command_chrome_artifact::{
    CommandChromeArtifactFrame, EguiCommandChromeFloatingArtifactFrame,
    EguiCommandChromeSearchArtifactFrame,
};

use crate::egui::raster_extent::LogicalRasterExtent;

use crate::egui::text_surface::SharedTextMetrics;

use crate::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceFrameRecord,
    TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use crate::egui::texture_cache::RgbaTextureCache;

use crate::molecule::RgbaColor;

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeText, CommandChromeToolbarEvent,
    FloatingCommandToolbarEvent,
};

use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect};

use crate::svg_raster::{UiSvgRasterError, UiSvgRasterizer};

use crate::text_raster::{PlatformTextRasterError, PlatformTextRasterizer};

use crate::text_surface::{TextSurface, TextSurfaceEvent};

use crate::theme::FontToken;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "command_chrome_types_tests.rs"]
mod tests;

pub struct EguiCommandChromeAdapter {
    pub(super) text_rasterizer: PlatformTextRasterizer,
    pub(super) svg_rasterizer: UiSvgRasterizer,
    pub(super) textures: RgbaTextureCache,
    pub(super) text_surface_adapter: EguiTextSurfaceAdapter,
    pub(super) search_surfaces: Option<SearchSurfaceState>,
    pub(super) metrics: SharedTextMetrics,
    pub(super) dropdown_primary_press: Option<(String, String)>,
    pub(super) floating_pointer_exclusions: Vec<UiRect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandChromeRasterStyle {
    pub font: FontToken,
    pub text_color_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub icon_color: RgbaColor,
    pub line_height_px: f32,
    pub icon_size_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromePaintStyle {
    pub action_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub hovered_action_rgba: [u8; RGBA_CHANNEL_COUNT],
    pub disabled_action_rgba: [u8; RGBA_CHANNEL_COUNT],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EguiCommandChromeSearchStyle {
    pub input_raster: TextSurfaceRasterStyle,
    pub input_paint: TextSurfacePaintStyle,
    pub input_width_px: u32,
    pub input_height_px: u32,
    pub gap_px: u32,
    pub control_padding_px: u32,
    pub active_control_rgba: [u8; RGBA_CHANNEL_COUNT],
}

#[path = "command_chrome_types/frames.rs"]
mod frames;
pub use frames::{
    EguiCommandChromeActionFrame, EguiCommandChromeDrawLayer, EguiCommandChromeDropdownFrame,
    EguiCommandChromeDropdownItemFrame, EguiCommandChromeFloatingFrameRecord,
    EguiCommandChromeFloatingOutput, EguiCommandChromeFrameRecord, EguiCommandChromeOutput,
    EguiCommandChromeSearchControlFrame, EguiCommandChromeSearchFrameRecord,
    EguiCommandChromeSearchOutput,
};

#[derive(Debug)]
pub enum EguiCommandChromeError {
    Text(PlatformTextRasterError),
    Svg(UiSvgRasterError),
    TextSurface(EguiTextSurfaceError),
    ArtifactSerialization(String),
}

pub(super) struct SearchSurfaceState {
    pub(super) strip_state_id: String,
    pub(super) query: TextSurface,
    pub(super) replace: TextSurface,
    pub(super) query_presentation: CommandChromeText,
    pub(super) replace_presentation: CommandChromeText,
    pub(super) input_width_px: u32,
    pub(super) input_height_px: u32,
    pub(super) replace_disabled: bool,
}

#[derive(Clone)]
pub(super) struct RenderedAction {
    pub(super) bounds: UiRect,
    pub(super) icon: Option<RenderedRaster>,
    pub(super) label: Option<RenderedRaster>,
    pub(super) icon_identity: Option<String>,
    pub(super) label_identity: Option<String>,
}

#[derive(Clone)]
pub(super) struct RenderedRaster {
    pub(super) identity: String,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) physical_width: u32,
    pub(super) physical_height: u32,
    pub(super) pixels: Vec<u8>,
}

#[path = "command_chrome_types/chrome_command_egui.rs"]
mod chrome_command_egui;
pub(super) use chrome_command_egui::logical_to_physical;
