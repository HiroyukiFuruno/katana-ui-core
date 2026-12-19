use super::adapter::EguiStatusBarAdapter;

use super::paint::StatusBarPaint;

use super::types::{
    EguiStatusBarError, EguiStatusBarOutput, StatusBarPaintOperation, StatusBarPaintOperationKind,
    StatusBarPaintPlan, StatusBarPaintTexture, StatusBarRenderStyle,
};

use crate::egui::texture_cache::RgbaTextureCache;

use crate::egui::texture_tiles::rgba_texture_tiles;

use crate::interaction::placement::{
    AnchorKind, Placement, PlacementConsumer, PlacementEngine, PlacementRequest, Rect, Size,
};

use crate::molecule::{StatusBar, StatusBarAction};

use crate::render_model::{RGBA_CHANNEL_COUNT, UiNodeId, UiTextSpan, UiTextSpanStyle};

use crate::text_raster::PlatformTextRasterRequest;

use sha2::{Digest, Sha256};

const POPOVER_OFFSET_PX: f32 = 12.0;

const POPOVER_TITLE_RGBA: [u8; RGBA_CHANNEL_COUNT] = [235, 235, 235, 255];

const POPOVER_BODY_RGBA: [u8; RGBA_CHANNEL_COUNT] = [205, 205, 205, 255];

const POPOVER_LINE_HEIGHT_PX: f32 = 19.0;

#[path = "popover/close_popover.rs"]
mod close_popover;
use close_popover::paint_overlay_tiles;

#[path = "popover/popover_open.rs"]
mod popover_open;
