use super::canvas::Canvas;

use super::presentation_frame_scale::{
    try_present_exact_integer_scale, try_present_exact_integer_scale_into,
    try_present_exact_integer_scale_region_into,
};

const RED_SHIFT: u32 = 16;

const GREEN_SHIFT: u32 = 8;

const BLUE_SHIFT: u32 = 0;

const CHANNEL_MASK: u32 = 0xff;

const SAMPLE_CENTER_OFFSET: f32 = 0.5;

#[derive(Clone, Copy)]
struct PresentationRect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl PresentationRect {
    fn fit(
        source_width: usize,
        source_height: usize,
        target_width: usize,
        target_height: usize,
    ) -> Self {
        let source_ratio = source_width as f32 / source_height as f32;
        let target_ratio = target_width as f32 / target_height as f32;
        if source_ratio > target_ratio {
            let height = (target_width as f32 / source_ratio).round() as usize;
            return Self {
                x: 0,
                y: (target_height.saturating_sub(height)) / 2,
                width: target_width,
                height,
            };
        }
        let width = (target_height as f32 * source_ratio).round() as usize;
        Self {
            x: (target_width.saturating_sub(width)) / 2,
            y: 0,
            width,
            height: target_height,
        }
    }

    const fn right(self) -> usize {
        self.x + self.width
    }

    const fn bottom(self) -> usize {
        self.y + self.height
    }
}

#[derive(Clone, Copy)]
struct SourceSample {
    x: f32,
    y: f32,
}

#[cfg(test)]
#[path = "presentation_frame/tests.rs"]
mod tests;

#[path = "presentation_frame/frame_present_window.rs"]
mod frame_present_window;
pub(super) use frame_present_window::{
    present_frame_for_window, present_frame_for_window_into, present_frame_region_for_window_into,
};

#[cfg(test)]
use frame_present_window::present_frame;
