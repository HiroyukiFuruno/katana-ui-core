use super::{Canvas, CanvasBlitRequest, HashMap, PhysicalCanvasBlitRequest};

impl Canvas {
    pub fn blit_canvas(&mut self, source: &Canvas, request: CanvasBlitRequest) {
        if source.scale_factor() != self.scale_factor()
            || !self.has_aligned_logical_blit_boundaries(source, request)
        {
            self.blit_scaled_canvas(source, request);
            return;
        }
        let dest_x = self.to_physical_x(request.dest_x);
        let dest_y = self.to_physical_y(request.dest_y);
        let width = self
            .to_physical_x(request.dest_x.saturating_add(request.width))
            .saturating_sub(dest_x);
        let height = self
            .to_physical_y(request.dest_y.saturating_add(request.height))
            .saturating_sub(dest_y);
        self.blit_canvas_physical(
            source,
            PhysicalCanvasBlitRequest {
                dest_x,
                dest_y,
                dest_logical_x: request.dest_x,
                dest_logical_y: request.dest_y,
                width,
                height,
                source_y: request.source_y,
                source_logical_y: source.logical_y_at_physical_position(request.source_y) as f32,
            },
        );
    }

    pub(super) fn blit_scaled_canvas(&mut self, source: &Canvas, request: CanvasBlitRequest) {
        let source_logical_y = source.logical_y_at_physical_position(request.source_y) as f32;
        let source_crop_logical_y = source_logical_y as usize;
        let source_crop_top = source.to_physical_y(source_crop_logical_y);
        for logical_y in 0..request.height {
            let source_y = request.source_y.saturating_add(
                source
                    .to_physical_y(source_crop_logical_y.saturating_add(logical_y))
                    .saturating_sub(source_crop_top),
            );
            if source_y >= source.height() {
                break;
            }
            let dest_top = self.to_physical_y(request.dest_y.saturating_add(logical_y));
            let dest_bottom = self.to_physical_y(request.dest_y.saturating_add(logical_y + 1));
            for logical_x in 0..request.width {
                let source_x = source.to_physical_x(logical_x);
                if source_x >= source.width() {
                    break;
                }
                let color = source.pixels()[source_y * source.width() + source_x];
                let dest_left = self.to_physical_x(request.dest_x.saturating_add(logical_x));
                let dest_right = self.to_physical_x(request.dest_x.saturating_add(logical_x + 1));
                for dest_y in dest_top..dest_bottom {
                    for dest_x in dest_left..dest_right {
                        self.set_physical(dest_x, dest_y, color);
                    }
                }
            }
        }
        self.blit_scaled_canvas_text_runs(source, request, source_logical_y);
    }

    pub(super) fn blit_scaled_canvas_text_runs(
        &mut self,
        source: &Canvas,
        request: CanvasBlitRequest,
        source_logical_y: f32,
    ) {
        let source_bottom = source_logical_y + request.height as f32;
        let mut target_logical_lines = HashMap::new();
        let mut target_visual_lines = HashMap::new();
        for run in source.text_runs() {
            let rect = run.rect();
            if rect.bottom() as f32 <= source_logical_y || rect.y as f32 >= source_bottom {
                continue;
            }
            let target_x = request.dest_x.saturating_add(rect.x);
            let target_y = request
                .dest_y
                .saturating_add((rect.y as f32 - source_logical_y).max(0.0).round() as usize);
            self.record_text_run_with_source_glyph_geometry(
                run,
                target_x,
                target_y,
                Self::target_logical_line_id(run.logical_line(), &mut target_logical_lines),
                Self::target_visual_line_id(run.visual_line, &mut target_visual_lines),
            );
        }
    }

    pub(in super::super) fn blit_canvas_physical(
        &mut self,
        source: &Canvas,
        request: PhysicalCanvasBlitRequest,
    ) {
        for y in 0..request.height {
            let source_y = request.source_y.saturating_add(y);
            if source_y >= source.height() {
                break;
            }
            self.blit_canvas_row(source, request, y, source_y);
        }
        self.blit_canvas_text_runs(source, request);
    }

    pub(super) fn blit_canvas_row(
        &mut self,
        source: &Canvas,
        request: PhysicalCanvasBlitRequest,
        dest_y_offset: usize,
        source_y: usize,
    ) {
        if self.copy_unclipped_canvas_row(source, request, dest_y_offset, source_y) {
            return;
        }
        let dest_y = request.dest_y.saturating_add(dest_y_offset);
        let copy_width = request
            .width
            .min(source.width())
            .min(self.width().saturating_sub(request.dest_x))
            .saturating_mul(usize::from(dest_y < self.height()));
        for x in 0..copy_width {
            let dest_x = request.dest_x.saturating_add(x);
            let color = source.pixels()[source_y * source.width() + x];
            self.set_physical(dest_x, dest_y, color);
        }
    }

    pub(super) fn blit_canvas_text_runs(
        &mut self,
        source: &Canvas,
        request: PhysicalCanvasBlitRequest,
    ) {
        let source_bottom = request.source_y.saturating_add(request.height);
        let source_y = request.source_logical_y;
        let mut target_logical_lines = HashMap::new();
        let mut target_visual_lines = HashMap::new();
        for run in source.text_runs() {
            let rect = run.rect();
            let physical_rect_top = source.to_physical_y(rect.y);
            let physical_rect_bottom = source.to_physical_y(rect.bottom());
            if physical_rect_bottom <= request.source_y || physical_rect_top >= source_bottom {
                continue;
            }
            let target_x = request.dest_logical_x.saturating_add(rect.x);
            let target_y = request
                .dest_logical_y
                .saturating_add((rect.y as f32 - source_y).round().max(0.0) as usize);
            self.record_text_run_with_source_glyph_geometry(
                run,
                target_x,
                target_y,
                Self::target_logical_line_id(run.logical_line(), &mut target_logical_lines),
                Self::target_visual_line_id(run.visual_line, &mut target_visual_lines),
            );
        }
    }
}
