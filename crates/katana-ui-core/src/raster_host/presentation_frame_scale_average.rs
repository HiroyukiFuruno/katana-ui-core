use super::canvas::Canvas;

const RED_SHIFT: u32 = 16;

const GREEN_SHIFT: u32 = 8;

const BLUE_SHIFT: u32 = 0;

const CHANNEL_MASK: u32 = 0xff;

const RED_BLUE_MASK: u32 = 0x00ff00ff;

const GREEN_MASK: u32 = 0x0000ff00;

const RED_BLUE_AVERAGE_BIAS_2X: u32 = 0x00020002;

const GREEN_AVERAGE_BIAS_2X: u32 = 0x00000200;

fn canvas_from_pixels(width: usize, height: usize, pixels: Vec<u32>) -> Canvas {
    Canvas {
        width,
        height,
        logical_width: width,
        logical_height: height,
        logical_phase_x: 0,
        logical_phase_y: 0.0,
        fractional_y_origin: 0.0,
        scale_factor: 1.0,
        raster_scale_factor: 1.0,
        image_surface_extent_mode:
            super::canvas_model::CanvasImageSurfaceExtentMode::LogicalDisplay,
        pixels,
        clip: None,
        text_runs: Vec::new(),
        active_text_selection_line: None,
        active_text_selection_visual_line: None,
        active_text_selection_separator: String::new(),
        active_text_selection_separator_is_auto: false,
        pending_text_selection_separator: String::new(),
        pending_text_selection_separator_is_auto: false,
        physical_y_offset: 0,
        grid_parent_clip_bottom: None,
    }
}

fn average_source_block(source: &Canvas, x: usize, y: usize, scale: usize) -> u32 {
    let mut red = 0;
    let mut green = 0;
    let mut blue = 0;
    for offset_y in 0..scale {
        let row_start = (y + offset_y) * source.width();
        for offset_x in 0..scale {
            let color = source.pixels()[row_start + x + offset_x];
            red += (color >> RED_SHIFT) & CHANNEL_MASK;
            green += (color >> GREEN_SHIFT) & CHANNEL_MASK;
            blue += (color >> BLUE_SHIFT) & CHANNEL_MASK;
        }
    }
    let count = (scale * scale) as u32;
    let half = count / 2;
    (((red + half) / count) << RED_SHIFT)
        | (((green + half) / count) << GREEN_SHIFT)
        | (((blue + half) / count) << BLUE_SHIFT)
}

#[cfg(test)]
#[path = "presentation_frame_scale_average/presentation_frame_scale_average_tests.rs"]
mod tests;

#[path = "presentation_frame_scale_average/average_down_scale.rs"]
mod average_down_scale;
pub(super) use average_down_scale::{
    scale_down_average, scale_down_average_2x_region_into, scale_down_average_into,
    scale_down_average_region_into,
};
