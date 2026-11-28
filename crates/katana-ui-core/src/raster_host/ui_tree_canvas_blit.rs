use super::canvas::Canvas;
use super::ui_tree_canvas_types::{CanvasBlitRequest, PhysicalCanvasBlitRequest};
use katana_ui_core::text_selection::UiTextSelectionRange;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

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

    fn has_aligned_logical_blit_boundaries(
        &self,
        source: &Canvas,
        request: CanvasBlitRequest,
    ) -> bool {
        let source_logical_y = source.logical_y_at_physical_position(request.source_y);
        if source.to_physical_y(source_logical_y) != request.source_y {
            return false;
        }
        let dest_left = self.to_physical_x(request.dest_x);
        let dest_top = self.to_physical_y(request.dest_y);
        let drawable_width = request
            .width
            .min(source.logical_width())
            .min(self.logical_width().saturating_sub(request.dest_x));
        let drawable_height = request
            .height
            .min(source.logical_height().saturating_sub(source_logical_y))
            .min(self.logical_height().saturating_sub(request.dest_y));
        (0..=drawable_width).all(|offset| {
            source.to_physical_x(offset)
                == self
                    .to_physical_x(request.dest_x.saturating_add(offset))
                    .saturating_sub(dest_left)
        }) && (0..=drawable_height).all(|offset| {
            source
                .to_physical_y(source_logical_y.saturating_add(offset))
                .saturating_sub(request.source_y)
                == self
                    .to_physical_y(request.dest_y.saturating_add(offset))
                    .saturating_sub(dest_top)
        })
    }

    fn blit_scaled_canvas(&mut self, source: &Canvas, request: CanvasBlitRequest) {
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

    fn blit_scaled_canvas_text_runs(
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

    pub(super) fn blit_canvas_physical(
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

    fn blit_canvas_row(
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

    fn blit_canvas_text_runs(&mut self, source: &Canvas, request: PhysicalCanvasBlitRequest) {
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

    fn record_text_run_with_source_glyph_geometry(
        &mut self,
        run: &super::text_selection::SelectableTextRun,
        target_x: usize,
        target_y: usize,
        logical_line: Option<u64>,
        visual_line: Option<u64>,
    ) {
        let rect = run.rect();
        if run.text().is_empty() {
            let mut copied_run =
                super::text_selection::SelectableTextRun::new_in_logical_line_with_separator(
                    "",
                    target_x,
                    target_y,
                    rect.width,
                    rect.height,
                    logical_line,
                    run.separator_before(),
                );
            copied_run.visual_line = visual_line;
            self.text_runs.push(copied_run);
            return;
        }
        let glyph_positions = Self::source_glyph_positions(run, rect.x);
        if glyph_positions.is_empty() {
            let run_start = self.text_runs.len();
            self.record_text_run_in_logical_line_with_separator(
                run.text(),
                target_x,
                target_y,
                rect.width,
                rect.height,
                logical_line,
                run.separator_before(),
            );
            if let Some(copied_run) = self.text_runs.get_mut(run_start) {
                copied_run.visual_line = visual_line;
            }
            return;
        }
        let mut copied_run =
            super::text_selection::SelectableTextRun::with_glyph_positions_in_logical_line_with_bidi_direction_and_separator(
                run.text(),
                target_x,
                target_y,
                rect.width,
                rect.height,
                &glyph_positions,
                logical_line,
                run.resolved_bidi_rtl(),
                run.separator_before(),
            );
        copied_run.visual_line = visual_line;
        self.text_runs.push(copied_run);
    }

    fn source_glyph_positions(
        run: &super::text_selection::SelectableTextRun,
        rect_x: usize,
    ) -> Vec<(usize, usize)> {
        run.text()
            .graphemes(true)
            .enumerate()
            .filter_map(|(index, _)| {
                let glyph = run
                    .model()
                    .highlight_rects(UiTextSelectionRange::new(index, index + 1))
                    .into_iter()
                    .next()?;
                Some((
                    (glyph.x - rect_x as i32).max(0) as usize,
                    glyph.width as usize,
                ))
            })
            .collect()
    }

    fn target_logical_line_id(
        source_logical_line: Option<u64>,
        target_logical_lines: &mut HashMap<u64, u64>,
    ) -> Option<u64> {
        source_logical_line.map(|source_logical_line| {
            *target_logical_lines
                .entry(source_logical_line)
                .or_insert_with(super::canvas_text_selection::next_text_selection_line_id)
        })
    }

    fn target_visual_line_id(
        source_visual_line: Option<u64>,
        target_visual_lines: &mut HashMap<u64, u64>,
    ) -> Option<u64> {
        source_visual_line.map(|source_visual_line| {
            *target_visual_lines
                .entry(source_visual_line)
                .or_insert_with(super::canvas_text_selection::next_text_selection_line_id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, CanvasBlitRequest};
    use katana_ui_core::text_selection::{
        UiTextLineBox, UiTextSelectionModel, UiTextSelectionRange,
    };

    #[test]
    fn aligned_blit_ignores_destination_clipped_extent() {
        let source = Canvas::new_scaled(2, 1, 1.25, 0x000000);
        let target = Canvas::new_scaled(1, 1, 1.25, 0x000000);

        assert!(target.has_aligned_logical_blit_boundaries(
            &source,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y: 0,
                width: 2,
                height: 1,
                source_y: 0,
            },
        ));
    }

    #[test]
    fn aligned_blit_keeps_the_final_physical_row_after_a_source_crop() {
        let mut source = Canvas::new_scaled(1, 2, 1.25, 0x000000);
        source.set_physical(0, 1, 0x112233);
        source.set_physical(0, 2, 0x445566);
        let mut target = Canvas::new_scaled_with_logical_phase(1, 2, 1.25, 0, 1.0, 0x000000);

        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y: 0,
                width: 1,
                height: 2,
                source_y: 1,
            },
        );

        assert_eq!(&[0x112233, 0x445566, 0x000000], target.pixels());
    }

    #[test]
    fn separate_blits_do_not_share_text_selection_lines() {
        let mut source = Canvas::new(80, 20, 0x000000);
        source.with_text_selection_line(|canvas| {
            canvas.record_text_run("A ", 0, 0, 16, 16);
            canvas.record_text_run("code", 16, 0, 32, 16);
        });
        let mut target = Canvas::new(80, 48, 0x000000);
        for dest_y in [0, 20] {
            target.blit_canvas(
                &source,
                CanvasBlitRequest {
                    dest_x: 0,
                    dest_y,
                    width: 80,
                    height: 20,
                    source_y: 0,
                },
            );
        }

        assert_eq!(
            Some("A code\nA code".to_string()),
            target.copy_text_in_selection(Some((0, 0)), Some((48, 36)))
        );
    }

    #[test]
    fn blit_preserves_rtl_glyph_geometry_for_partial_selection_and_copy() {
        let mut source = Canvas::new(48, 8, 0x000000);
        source.record_text_run_with_glyph_positions(
            "אבג",
            4,
            2,
            30,
            2,
            &[(20, 10), (10, 10), (0, 10)],
        );
        let mut target = Canvas::new(80, 12, 0x000000);

        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 30,
                dest_y: 1,
                width: 48,
                height: 8,
                source_y: 0,
            },
        );

        let run = &target.text_runs()[0];
        assert_eq!(
            vec![katana_ui_core::render_model::UiRect::new(34, 3, 10, 2)],
            run.model().highlight_rects(UiTextSelectionRange::new(2, 3))
        );
        assert_eq!(
            Some("ג".to_string()),
            target.copy_text_in_selection(Some((34, 4)), Some((44, 4)))
        );
    }

    #[test]
    fn blit_preserves_resolved_direction_for_a_single_fragment() {
        let mut source = Canvas::new(24, 12, 0x000000);
        source.record_text_run_with_glyph_positions_with_bidi_direction(
            "a",
            4,
            3,
            10,
            10,
            &[(0, 10)],
            Some(true),
        );
        let mut target = Canvas::new(48, 16, 0x000000);

        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 20,
                dest_y: 1,
                width: 24,
                height: 12,
                source_y: 0,
            },
        );

        let run = &target.text_runs()[0];
        assert_eq!(Some(true), run.resolved_bidi_rtl());
        assert_eq!(1, run.model().point_to_caret(25, 5));
        assert_eq!(0, run.model().point_to_caret(33, 5));
    }

    #[test]
    fn scaled_blit_preserves_text_selection_geometry() {
        let mut source = Canvas::new_scaled(24, 12, 1.25, 0x000000);
        source.record_text_run_with_glyph_positions("ab", 4, 3, 16, 8, &[(0, 8), (8, 8)]);
        let mut target = Canvas::new(48, 24, 0x000000);

        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 12,
                dest_y: 4,
                width: 24,
                height: 12,
                source_y: 0,
            },
        );

        assert_eq!(
            Some("ab".to_owned()),
            target.copy_text_in_selection(Some((16, 7)), Some((32, 11)))
        );
        assert_eq!(
            vec![katana_ui_core::render_model::UiRect::new(16, 7, 8, 8)],
            target.text_runs()[0]
                .model()
                .highlight_rects(UiTextSelectionRange::new(0, 1))
        );
    }

    #[test]
    fn blit_falls_back_to_uniform_geometry_when_source_glyphs_are_unavailable() {
        let mut source = Canvas::new(24, 12, 0x000000);
        source.record_text_run("fallback", 4, 3, 16, 8);
        source.text_runs[0].model =
            UiTextSelectionModel::new("fallback", vec![UiTextLineBox::new(0..8, Vec::new())]);
        let mut target = Canvas::new(48, 24, 0x000000);

        target.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 12,
                dest_y: 4,
                width: 24,
                height: 12,
                source_y: 0,
            },
        );

        assert_eq!(
            Some("fallback".to_owned()),
            target.copy_text_in_selection(Some((16, 7)), Some((32, 11)))
        );
    }
}
