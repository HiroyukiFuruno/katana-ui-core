use super::{
    BODY_TEXT, CODE_TEXT, Canvas, PIXEL_CENTER_OFFSET, RgbaBlitRequest, TEXT_SIZE, TextRenderer,
    packed_rgb, rgba_alpha, rgba_sample,
};

impl Canvas {
    pub fn draw_text(&mut self, x: usize, y: usize, text: &str, color: u32) {
        self.draw_text_with_role("body", x, y, text, color);
    }

    pub fn draw_text_with_role(&mut self, role: &str, x: usize, y: usize, text: &str, color: u32) {
        with_text_renderer(role, |renderer| {
            renderer.draw(self, text, x, y, TEXT_SIZE, color);
        });
    }

    pub fn text_width_with_role(&self, role: &str, text: &str) -> usize {
        with_text_renderer(role, |renderer| renderer.measure_width(text, TEXT_SIZE))
    }

    pub fn blit_rgba(&mut self, source: RgbaBlitRequest<'_>) {
        if source.width == 0 || source.area.width == 0 || source.area.height == 0 {
            return;
        }
        if !source_has_retina_pixels(&source) {
            self.blit_rgba_logical(source);
            return;
        }
        let target = self.unclipped_physical_target(source.area);
        if target.width == 0 || target.height == 0 {
            return;
        }
        for y in 0..target.visible_height {
            let target_y = target.visible_y_offset.saturating_add(y);
            let source_y = source_region_sample_position(
                target_y,
                source.source.y,
                source.source.height,
                target.height,
            );
            if source_y >= source.height as f32 {
                break;
            }
            self.blit_rgba_row(
                &source,
                target.left,
                target.top,
                y,
                source_y,
                target.visible_width,
                target.width,
                target.visible_x_offset,
            );
        }
    }

    pub(super) fn blit_rgba_logical(&mut self, source: RgbaBlitRequest<'_>) {
        for y in 0..source.area.height {
            let source_y = source_region_sample_position(
                y,
                source.source.y,
                source.source.height,
                source.area.height,
            );
            if source_y >= source.height as f32 {
                break;
            }
            self.blit_rgba_logical_row(&source, y, source_y);
        }
    }

    pub(super) fn blit_rgba_logical_row(
        &mut self,
        source: &RgbaBlitRequest<'_>,
        dest_y_offset: usize,
        source_y: f32,
    ) {
        let dest_y = source.area.y.saturating_add(dest_y_offset);
        for x in 0..source.area.width {
            let source_x = source_region_sample_position(
                x,
                source.source.x,
                source.source.width,
                source.area.width,
            );
            if source_x >= source.width as f32 {
                break;
            }
            self.put_rgba_logical_sample(source, source.area.x + x, dest_y, source_x, source_y);
        }
    }

    pub(super) fn blit_rgba_row(
        &mut self,
        source: &RgbaBlitRequest<'_>,
        left: usize,
        top: usize,
        dest_y_offset: usize,
        source_y: f32,
        visible_width: usize,
        target_width: usize,
        visible_x_offset: usize,
    ) {
        let dest_y = top.saturating_add(dest_y_offset);
        for x in 0..visible_width {
            let target_x = visible_x_offset.saturating_add(x);
            let source_x = source_region_sample_position(
                target_x,
                source.source.x,
                source.source.width,
                target_width,
            );
            if source_x >= source.width as f32 {
                break;
            }
            self.put_rgba_sample(source, left + x, dest_y, source_x, source_y);
        }
    }

    pub(super) fn put_rgba_logical_sample(
        &mut self,
        source: &RgbaBlitRequest<'_>,
        x: usize,
        y: usize,
        sx: f32,
        sy: f32,
    ) {
        let sample = rgba_sample(source, sx, sy);
        let alpha = rgba_alpha(sample);
        if alpha == 0 {
            return;
        }
        let color = packed_rgb(sample);
        if alpha == u8::MAX {
            self.set(x, y, color);
            return;
        }
        self.blend(x, y, color, alpha);
    }
}

pub(super) fn source_has_retina_pixels(source: &RgbaBlitRequest<'_>) -> bool {
    source.width as usize > source.area.width || source.height as usize > source.area.height
}

pub(super) fn source_region_sample_position(
    target_index: usize,
    source_start: f32,
    source_extent: f32,
    target_extent: usize,
) -> f32 {
    let target_extent = target_extent.max(1) as f32;
    (source_start + (target_index as f32 + PIXEL_CENTER_OFFSET) * source_extent / target_extent
        - PIXEL_CENTER_OFFSET)
        .max(0.0)
}

pub(super) fn with_text_renderer<T>(
    role: &str,
    operation: impl FnOnce(&mut TextRenderer) -> T,
) -> T {
    if role == "code" {
        return CODE_TEXT.with(|renderer| operation(&mut renderer.borrow_mut()));
    }
    BODY_TEXT.with(|renderer| operation(&mut renderer.borrow_mut()))
}
