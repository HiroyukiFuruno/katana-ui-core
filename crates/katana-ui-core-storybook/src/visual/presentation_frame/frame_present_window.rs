use super::{
    BLUE_SHIFT, CHANNEL_MASK, Canvas, GREEN_SHIFT, PresentationRect, RED_SHIFT,
    SAMPLE_CENTER_OFFSET, SourceSample, try_present_exact_integer_scale,
    try_present_exact_integer_scale_into, try_present_exact_integer_scale_region_into,
};

#[must_use]
pub(in super::super) fn present_frame_for_window(
    source: &Canvas,
    width: usize,
    height: usize,
    fill: u32,
) -> Canvas {
    present_frame(source, width, height, fill)
}

pub(in super::super) fn present_frame_for_window_into(
    source: &Canvas,
    target: &mut Canvas,
    width: usize,
    height: usize,
    fill: u32,
) {
    if width == 0 || height == 0 {
        *target = Canvas::new(1, 1, fill);
        return;
    }
    if source.width() == 0 || source.height() == 0 {
        *target = Canvas::new(width, height, fill);
        return;
    }
    let rect = PresentationRect::fit(source.width(), source.height(), width, height);
    if rect.x == 0
        && rect.y == 0
        && rect.width == width
        && rect.height == height
        && try_present_exact_integer_scale_into(source, target, width, height)
    {
        return;
    }
    *target = present_frame(source, width, height, fill);
}

pub(in super::super) fn present_frame_region_for_window_into(
    source: &Canvas,
    target: &mut Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> bool {
    if width == 0 || height == 0 {
        return true;
    }
    if source.width() == 0 || source.height() == 0 || target.width() == 0 || target.height() == 0 {
        return false;
    }
    let rect = PresentationRect::fit(
        source.width(),
        source.height(),
        target.width(),
        target.height(),
    );
    rect.x == 0
        && rect.y == 0
        && rect.width == target.width()
        && rect.height == target.height()
        && try_present_exact_integer_scale_region_into(source, target, x, y, width, height)
}

#[must_use]
pub(super) fn present_frame(source: &Canvas, width: usize, height: usize, fill: u32) -> Canvas {
    if width == 0 || height == 0 {
        return Canvas::new(1, 1, fill);
    }
    if source.width() == width && source.height() == height {
        return source.clone();
    }
    if source.width() == 0 || source.height() == 0 {
        return Canvas::new(width, height, fill);
    }
    let rect = PresentationRect::fit(source.width(), source.height(), width, height);
    if rect.x == 0
        && rect.y == 0
        && rect.width == width
        && rect.height == height
        && let Some(presented) = try_present_exact_integer_scale(source, width, height)
    {
        return presented;
    }
    let mut target = Canvas::new(width, height, fill);
    for y in rect.y..rect.bottom().min(height) {
        for x in rect.x..rect.right().min(width) {
            let sample = SourceSample::from_target(x, y, source, rect);
            target.set_physical(x, y, sample_bilinear(source, sample));
        }
    }
    target
}

impl SourceSample {
    pub(super) fn from_target(x: usize, y: usize, source: &Canvas, rect: PresentationRect) -> Self {
        let local_x = x.saturating_sub(rect.x) as f32 + SAMPLE_CENTER_OFFSET;
        let local_y = y.saturating_sub(rect.y) as f32 + SAMPLE_CENTER_OFFSET;
        let source_x = local_x * source.width() as f32 / rect.width as f32 - SAMPLE_CENTER_OFFSET;
        let source_y = local_y * source.height() as f32 / rect.height as f32 - SAMPLE_CENTER_OFFSET;
        Self {
            x: source_x.clamp(0.0, (source.width() - 1) as f32),
            y: source_y.clamp(0.0, (source.height() - 1) as f32),
        }
    }
}

pub(super) fn sample_bilinear(source: &Canvas, sample: SourceSample) -> u32 {
    let left = sample.x.floor() as usize;
    let top = sample.y.floor() as usize;
    let right = (left + 1).min(source.width() - 1);
    let bottom = (top + 1).min(source.height() - 1);
    let tx = sample.x - left as f32;
    let ty = sample.y - top as f32;
    let top_color = mix_float(pixel(source, left, top), pixel(source, right, top), tx);
    let bottom_color = mix_float(
        pixel(source, left, bottom),
        pixel(source, right, bottom),
        tx,
    );
    mix_float(top_color, bottom_color, ty)
}

pub(super) fn pixel(source: &Canvas, x: usize, y: usize) -> u32 {
    source.pixels()[y * source.width() + x]
}

pub(super) fn mix_float(left: u32, right: u32, ratio: f32) -> u32 {
    let red = mix_channel(left, right, ratio, RED_SHIFT);
    let green = mix_channel(left, right, ratio, GREEN_SHIFT);
    let blue = mix_channel(left, right, ratio, BLUE_SHIFT);
    (red << RED_SHIFT) | (green << GREEN_SHIFT) | blue
}

pub(super) fn mix_channel(left: u32, right: u32, ratio: f32, shift: u32) -> u32 {
    let left_channel = ((left >> shift) & CHANNEL_MASK) as f32;
    let right_channel = ((right >> shift) & CHANNEL_MASK) as f32;
    (left_channel + (right_channel - left_channel) * ratio).round() as u32
}
