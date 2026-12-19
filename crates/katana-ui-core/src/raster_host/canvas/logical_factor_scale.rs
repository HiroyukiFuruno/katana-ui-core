use super::Canvas;

impl Canvas {
    #[must_use]
    pub fn logical_height(&self) -> usize {
        self.logical_height
    }

    #[must_use]
    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    #[must_use]
    pub fn raster_scale_factor(&self) -> f32 {
        self.raster_scale_factor
    }

    #[must_use]
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    #[must_use]
    pub fn non_background_pixels(&self, background: u32) -> usize {
        self.pixels.iter().filter(|it| **it != background).count()
    }

    pub(crate) fn with_clip(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        draw: &mut dyn FnMut(&mut Self),
    ) {
        let Some(next) = self.to_physical_clip(x, y, width, height) else {
            return;
        };
        let previous = self.clip;
        self.clip = match previous {
            Some(current) => current.intersect(next),
            None => Some(next),
        };
        if self.clip.is_some() {
            draw(self);
        }
        self.clip = previous;
    }

    pub(crate) fn with_clip_at_logical_y(
        &mut self,
        x: usize,
        y: f32,
        width: usize,
        height: f32,
        draw: &mut dyn FnMut(&mut Self),
    ) {
        let Some(next) = self.visible_rect_at_logical_y(x, y, width, height) else {
            return;
        };
        let previous = self.clip;
        self.clip = match previous {
            Some(current) => current.intersect(next),
            None => Some(next),
        };
        if self.clip.is_some() {
            draw(self);
        }
        self.clip = previous;
    }

    pub fn set(&mut self, x: usize, y: usize, color: u32) {
        let Some((left, right)) = self.physical_span_x(x) else {
            return;
        };
        let Some((top, bottom)) = self.physical_span_y(y) else {
            return;
        };
        for current_y in top..bottom {
            for current_x in left..right {
                self.set_physical(current_x, current_y, color);
            }
        }
    }

    pub(crate) fn set_physical(&mut self, x: usize, y: usize, color: u32) {
        if x >= self.width || y >= self.height || !self.clip.is_none_or(|clip| clip.contains(x, y))
        {
            return;
        }
        self.pixels[y * self.width + x] = color;
    }
}
