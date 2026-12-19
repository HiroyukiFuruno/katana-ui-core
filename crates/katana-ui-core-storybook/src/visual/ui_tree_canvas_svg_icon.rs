use super::canvas::Canvas;
use katana_ui_core::molecule::RgbaColor;
use katana_ui_core::render_model::UiIconProps;
use katana_ui_core::svg_raster::{UiSvgRasterRequest, UiSvgRasterizer};
use std::cell::RefCell;

const RGBA_CHANNEL_COUNT: usize = 4;
const RED_CHANNEL_INDEX: usize = 0;
const GREEN_CHANNEL_INDEX: usize = 1;
const BLUE_CHANNEL_INDEX: usize = 2;
const ALPHA_CHANNEL_INDEX: usize = 3;
const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;
const CHANNEL_MASK: u32 = 0xff;

thread_local! {
    static SVG_RASTERIZER: RefCell<UiSvgRasterizer> = RefCell::new(UiSvgRasterizer::default());
}

pub(super) struct SvgIconRaster;

impl SvgIconRaster {
    pub(super) fn draw(
        canvas: &mut Canvas,
        icon: &UiIconProps,
        left: usize,
        top: usize,
        size: usize,
        color: u32,
    ) -> bool {
        let physical_left = canvas.to_physical_x(left);
        let physical_top = canvas.to_physical_y(top);
        let physical_size = canvas.logical_scale(size).max(1).min(u32::MAX as usize) as u32;
        let request = UiSvgRasterRequest {
            icon: icon.clone(),
            width_px: physical_size,
            height_px: physical_size,
            color: rgba_color(color),
        };
        let raster = SVG_RASTERIZER.with(|rasterizer| rasterizer.borrow_mut().rasterize(&request));
        let Ok(raster) = raster else {
            return false;
        };

        let raster_width = raster.width_px as usize;
        let raster_height = raster.height_px as usize;
        for y in 0..raster_height {
            for x in 0..raster_width {
                let index = (y * raster_width + x) * RGBA_CHANNEL_COUNT;
                let pixel = &raster.rgba_unmultiplied[index..index + RGBA_CHANNEL_COUNT];
                if pixel[ALPHA_CHANNEL_INDEX] == 0 {
                    continue;
                }
                let color = (u32::from(pixel[RED_CHANNEL_INDEX]) << RED_SHIFT)
                    | (u32::from(pixel[GREEN_CHANNEL_INDEX]) << GREEN_SHIFT)
                    | u32::from(pixel[BLUE_CHANNEL_INDEX]);
                canvas.blend_physical(
                    physical_left.saturating_add(x),
                    physical_top.saturating_add(y),
                    color,
                    pixel[ALPHA_CHANNEL_INDEX],
                );
            }
        }
        true
    }
}

fn rgba_color(color: u32) -> RgbaColor {
    RgbaColor::new(
        ((color >> RED_SHIFT) & CHANNEL_MASK) as u8,
        ((color >> GREEN_SHIFT) & CHANNEL_MASK) as u8,
        (color & CHANNEL_MASK) as u8,
        u8::MAX,
    )
}

#[cfg(test)]
#[path = "ui_tree_canvas_svg_icon/tests.rs"]
mod tests;
