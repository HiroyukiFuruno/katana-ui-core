use super::command_chrome_artifact::{
    CommandChromePaintOperation, CommandChromePaintOperationKind, CommandChromePaintPlan,
    CommandChromePaintTexture,
};

use super::command_chrome_dropdown::DropdownPresentation;

use super::command_chrome_types::{
    CommandChromePaintStyle, EguiCommandChromeDrawLayer, EguiCommandChromeFrameRecord,
    RenderedAction, RenderedRaster,
};

use crate::egui::texture_cache::RgbaTextureCache;

use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect};

#[path = "command_chrome_paint/render.rs"]
mod render;

const ACTION_PADDING_PX: u32 = 8;

pub(super) struct ActionPaintSource {
    primary_bounds: UiRect,
    secondary_bounds: Option<UiRect>,
    primary_hovered: bool,
    secondary_hovered: bool,
    disabled: bool,
    rendered: RenderedAction,
}

pub(super) struct DropdownPaintSource {
    bounds: UiRect,
    background_rgba: [u8; RGBA_CHANNEL_COUNT],
    actions: Vec<ActionPaintSource>,
}

fn action_fill(
    disabled: bool,
    hovered: bool,
    style: &CommandChromePaintStyle,
) -> [u8; RGBA_CHANNEL_COUNT] {
    if disabled {
        style.disabled_action_rgba
    } else if hovered {
        style.hovered_action_rgba
    } else {
        style.action_rgba
    }
}

fn fill(
    clip_bounds: UiRect,
    bounds: UiRect,
    color_rgba: [u8; RGBA_CHANNEL_COUNT],
) -> CommandChromePaintOperation {
    layered_fill(
        EguiCommandChromeDrawLayer::ActionFill,
        clip_bounds,
        bounds,
        color_rgba,
    )
}

pub(super) fn layered_fill(
    layer: EguiCommandChromeDrawLayer,
    clip_bounds: UiRect,
    bounds: UiRect,
    color_rgba: [u8; RGBA_CHANNEL_COUNT],
) -> CommandChromePaintOperation {
    CommandChromePaintOperation {
        layer,
        clip_bounds,
        kind: CommandChromePaintOperationKind::Fill { bounds, color_rgba },
    }
}

pub(super) fn texture(
    layer: EguiCommandChromeDrawLayer,
    clip_bounds: UiRect,
    bounds: UiRect,
    texture: CommandChromePaintTexture,
) -> CommandChromePaintOperation {
    CommandChromePaintOperation {
        layer,
        clip_bounds,
        kind: CommandChromePaintOperationKind::Texture { bounds, texture },
    }
}

pub(super) fn texture_from_raster(raster: &RenderedRaster) -> CommandChromePaintTexture {
    CommandChromePaintTexture {
        identity: raster.identity.clone(),
        width: raster.physical_width,
        height: raster.physical_height,
        rgba_pixels: raster.pixels.clone(),
    }
}

fn raster_bounds(x: i32, action_bounds: UiRect, raster: &RenderedRaster) -> UiRect {
    UiRect::new(
        x,
        action_bounds
            .y
            .saturating_add_unsigned(action_bounds.height.saturating_sub(raster.height) / 2),
        raster.width,
        raster.height,
    )
}

#[path = "command_chrome_paint/paint_action_source.rs"]
mod paint_action_source;
pub(super) use paint_action_source::{
    build_toolbar_paint_plan, paint_command_chrome, plan_surface_bounds, union_bounds,
};
