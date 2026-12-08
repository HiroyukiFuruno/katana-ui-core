use super::canvas_clip::CanvasClip;
use super::canvas_model::Canvas;

impl Canvas {
    pub(super) fn grid_bottom_border_y(&self, y: usize) -> usize {
        let bottom = self
            .clip
            .map(|clip| clip.bottom())
            .into_iter()
            .chain(self.grid_parent_clip_bottom)
            .min();
        let start = self.unclipped_physical_y(y);
        let end = self.unclipped_physical_y(y.saturating_add(1));
        if bottom.is_some_and(|limit| start < limit && limit < end) {
            y.saturating_sub(1)
        } else {
            y
        }
    }

    pub(super) fn with_aligned_grid_border_y(&mut self, draw: impl FnOnce(&mut Self)) {
        let scale = self.scale_factor();
        let previous_offset = self.physical_y_offset;
        let previous_phase = self.logical_phase_y;
        if scale >= 2.0 && scale.fract() == 0.0 {
            /* WHY: 整数倍率では、表示時に平均化する画素の境界へ罫線とそのクリップを揃える。 */
            let step = scale as usize;
            let phase = (self.logical_phase_y * f64::from(scale))
                .round()
                .rem_euclid(f64::from(scale)) as usize;
            let aligned = previous_offset
                .saturating_add(phase)
                .saturating_add(step / 2)
                / step
                * step;
            self.physical_y_offset = aligned.checked_sub(phase).unwrap_or(step - phase);
            self.logical_phase_y = 0.0;
        }
        draw(self);
        self.logical_phase_y = previous_phase;
        self.physical_y_offset = previous_offset;
    }

    /// 小数の論理原点を、既存の整数描画 API に渡す直前まで保持する。
    pub(crate) fn with_fractional_y_origin<T>(
        &mut self,
        logical_origin: f32,
        integer_origin: usize,
        draw: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let physical_origin = self.fractional_to_physical_y(logical_origin);
        let integer_physical_origin = self.logical_to_physical_y(integer_origin);
        let previous_offset = self.physical_y_offset;
        let previous_fractional_y_origin = self.fractional_y_origin;
        self.fractional_y_origin = f64::from(logical_origin);
        self.physical_y_offset =
            previous_offset.saturating_add(physical_origin.saturating_sub(integer_physical_origin));
        let result = draw(self);
        self.physical_y_offset = previous_offset;
        self.fractional_y_origin = previous_fractional_y_origin;
        result
    }

    pub(crate) fn translate_physical_y(&self, y: usize) -> usize {
        y.saturating_add(self.physical_y_offset)
    }

    pub(super) fn visible_rect_at_logical_y(
        &self,
        x: usize,
        y: f32,
        width: usize,
        height: f32,
    ) -> Option<CanvasClip> {
        if !y.is_finite() || !height.is_finite() || height <= 0.0 || width == 0 {
            return None;
        }
        let left = self.to_physical_x(x);
        let top = self
            .translate_physical_y(self.fractional_to_physical_y(y))
            .min(self.height());
        let bottom = self
            .translate_physical_y(self.fractional_to_physical_y(y + height))
            .min(self.height());
        if left >= self.width() || top >= self.height() {
            return None;
        }
        let right = self.to_physical_x(x.saturating_add(width)).max(left + 1);
        if bottom <= top {
            return None;
        }
        let rect = CanvasClip {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        };
        match self.clip {
            Some(clip) => rect.intersect(clip),
            None => Some(rect),
        }
    }
}
