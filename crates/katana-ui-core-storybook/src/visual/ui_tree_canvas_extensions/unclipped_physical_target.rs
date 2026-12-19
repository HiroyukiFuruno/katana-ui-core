use super::{Canvas, PhysicalImageTarget, RgbaBlitRequest, packed_rgb, rgba_alpha, rgba_sample};

impl Canvas {
    pub(super) fn unclipped_physical_target(
        &self,
        area: super::super::ui_tree_canvas_types::UiTreeRenderArea,
    ) -> PhysicalImageTarget {
        let unclipped_left = self.unclipped_physical_x(area.x);
        let unclipped_top = self.unclipped_physical_y(area.y);
        let unclipped_right = self.unclipped_physical_x(area.x.saturating_add(area.width));
        let unclipped_bottom = self.unclipped_physical_y(area.y.saturating_add(area.height));
        if unclipped_left >= self.width
            || unclipped_top >= self.height
            || unclipped_right <= unclipped_left
            || unclipped_bottom <= unclipped_top
        {
            return PhysicalImageTarget::default();
        }
        let left = unclipped_left.min(self.width);
        let top = unclipped_top.min(self.height);
        let right = unclipped_right.min(self.width);
        let bottom = unclipped_bottom.min(self.height);
        PhysicalImageTarget {
            left,
            top,
            width: unclipped_right.saturating_sub(unclipped_left),
            height: unclipped_bottom.saturating_sub(unclipped_top),
            visible_width: right.saturating_sub(left),
            visible_height: bottom.saturating_sub(top),
            visible_x_offset: left.saturating_sub(unclipped_left),
            visible_y_offset: top.saturating_sub(unclipped_top),
        }
    }

    pub(super) fn put_rgba_sample(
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
            self.set_physical(x, y, color);
            return;
        }
        self.blend_physical(x, y, color, alpha);
    }
}
