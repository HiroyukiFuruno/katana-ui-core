use super::{Canvas, CanvasClip, CanvasImageSurfaceExtentMode, RECT_BORDER_WIDTH, blend_color};

impl Canvas {
    #[must_use]
    pub fn with_reference_capture_image_surface_extents(mut self) -> Self {
        self.image_surface_extent_mode = CanvasImageSurfaceExtentMode::RasterPresentation;
        self
    }

    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    #[must_use]
    pub fn logical_width(&self) -> usize {
        self.logical_width
    }

    pub(in super::super) fn uses_reference_capture_image_surface_extents(&self) -> bool {
        self.image_surface_extent_mode == CanvasImageSurfaceExtentMode::RasterPresentation
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        let Some(rect) = self.visible_rect(x, y, width, height) else {
            return;
        };
        for current_y in rect.y..rect.bottom() {
            let start = current_y * self.width + rect.x;
            let end = current_y * self.width + rect.right();
            self.pixels[start..end].fill(color);
        }
    }

    pub(crate) fn fill_rect_at_logical_y(
        &mut self,
        x: usize,
        y: f32,
        width: usize,
        height: f32,
        color: u32,
    ) {
        let Some(rect) = self.visible_rect_at_logical_y(x, y, width, height) else {
            return;
        };
        for current_y in rect.y..rect.bottom() {
            let start = current_y * self.width + rect.x;
            let end = current_y * self.width + rect.right();
            self.pixels[start..end].fill(color);
        }
    }

    pub(crate) fn blend_rect_at_logical_y(
        &mut self,
        x: usize,
        y: f32,
        width: usize,
        height: f32,
        color: u32,
        alpha: u8,
    ) {
        let Some(rect) = self.visible_rect_at_logical_y(x, y, width, height) else {
            return;
        };
        for current_y in rect.y..rect.bottom() {
            for current_x in rect.x..rect.right() {
                self.blend_physical(current_x, current_y, color, alpha);
            }
        }
    }

    #[must_use]
    pub(in super::super) fn visible_rect(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    ) -> Option<CanvasClip> {
        let rect = self.to_physical_clip(x, y, width, height)?;
        match self.clip {
            Some(clip) => rect.intersect(clip),
            None => Some(rect),
        }
    }

    pub fn stroke_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.fill_rect(x, y, width, RECT_BORDER_WIDTH, color);
        self.fill_rect(
            x,
            y + height - RECT_BORDER_WIDTH,
            width,
            RECT_BORDER_WIDTH,
            color,
        );
        self.fill_rect(x, y, RECT_BORDER_WIDTH, height, color);
        self.fill_rect(
            x + width - RECT_BORDER_WIDTH,
            y,
            RECT_BORDER_WIDTH,
            height,
            color,
        );
    }

    pub fn blend(&mut self, x: usize, y: usize, color: u32, alpha: u8) {
        let Some((left, right)) = self.physical_span_x(x) else {
            return;
        };
        let Some((top, bottom)) = self.physical_span_y(y) else {
            return;
        };
        for current_y in top..bottom {
            for current_x in left..right {
                self.blend_physical(current_x, current_y, color, alpha)
            }
        }
    }

    pub(crate) fn blend_physical(&mut self, x: usize, y: usize, color: u32, alpha: u8) {
        if x >= self.width || y >= self.height || !self.clip.is_none_or(|clip| clip.contains(x, y))
        {
            return;
        }
        let index = y * self.width + x;
        self.pixels[index] = blend_color(self.pixels[index], color, alpha);
    }

    pub fn blend_rect(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: u32,
        alpha: u8,
    ) {
        let Some(rect) = self.visible_rect(x, y, width, height) else {
            return;
        };
        for current_y in rect.y..rect.bottom() {
            let left = current_y * self.width + rect.x;
            let right = current_y * self.width + rect.right();
            for pixel in &mut self.pixels[left..right] {
                *pixel = blend_color(*pixel, color, alpha);
            }
        }
    }
}
