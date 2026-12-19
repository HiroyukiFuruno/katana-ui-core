use super::{Canvas, CanvasBlitRequest, HashMap, UiTextSelectionRange, UnicodeSegmentation};

impl Canvas {
    pub(super) fn has_aligned_logical_blit_boundaries(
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

    pub(super) fn record_text_run_with_source_glyph_geometry(
        &mut self,
        run: &super::super::text_selection::SelectableTextRun,
        target_x: usize,
        target_y: usize,
        logical_line: Option<u64>,
        visual_line: Option<u64>,
    ) {
        let rect = run.rect();
        if run.text().is_empty() {
            let mut copied_run =
                super::super::text_selection::SelectableTextRun::new_in_logical_line_with_separator(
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
        super::super::text_selection::SelectableTextRun::with_glyph_positions_in_logical_line_with_bidi_direction_and_separator(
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

    pub(super) fn source_glyph_positions(
        run: &super::super::text_selection::SelectableTextRun,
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

    pub(super) fn target_logical_line_id(
        source_logical_line: Option<u64>,
        target_logical_lines: &mut HashMap<u64, u64>,
    ) -> Option<u64> {
        source_logical_line.map(|source_logical_line| {
            *target_logical_lines
                .entry(source_logical_line)
                .or_insert_with(super::super::canvas_text_selection::next_text_selection_line_id)
        })
    }

    pub(super) fn target_visual_line_id(
        source_visual_line: Option<u64>,
        target_visual_lines: &mut HashMap<u64, u64>,
    ) -> Option<u64> {
        source_visual_line.map(|source_visual_line| {
            *target_visual_lines
                .entry(source_visual_line)
                .or_insert_with(super::super::canvas_text_selection::next_text_selection_line_id)
        })
    }
}
