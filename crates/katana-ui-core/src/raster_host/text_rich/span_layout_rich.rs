use super::{Canvas, RichTextBidiContext, RichTextLineSpan, TextRenderer, default_line_height};

impl TextRenderer {
    pub(in crate::raster_host) fn measure_rich_span_layout_with_bidi_context(
        &self,
        source_spans: &[RichTextLineSpan],
        bidi_context: Option<&RichTextBidiContext>,
        resolved_rtl: bool,
    ) -> (Vec<(usize, usize)>, usize) {
        let source_text = source_spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        let spans = Self::rich_raster_spans(source_spans, bidi_context);
        let font = self.font_with_size(
            source_spans
                .first()
                .map(|span| span.style.size)
                .unwrap_or(self.font.size),
        );
        let line_height_px = source_spans
            .iter()
            .map(|span| default_line_height(span.style.size))
            .fold(default_line_height(font.size), f32::max);
        let Some(raster) = self.rasterize(spans, font, 1.0, line_height_px) else {
            return fallback_rich_span_layout(self, source_spans);
        };
        let prefix_len = bidi_context.map_or(0, |context| context.prefix.len());
        let layout = source_span_layout(
            source_spans,
            &raster.grapheme_bounds,
            prefix_len,
            resolved_rtl,
        );
        let width = super::super::text_runtime_paint::text_run_selection_width(
            &source_text,
            &raster,
            prefix_len,
        );
        (layout, width)
    }

    pub(crate) fn draw_rich_line_signed_with_bidi_context_and_resolved_direction(
        &self,
        canvas: &mut Canvas,
        spans: &[RichTextLineSpan],
        bidi_context: &RichTextBidiContext,
        x: isize,
        y: usize,
        resolved_rtl: Option<bool>,
    ) {
        self.draw_rich_line_signed_with_optional_bidi_context(
            canvas,
            spans,
            Some(bidi_context),
            x,
            y,
            resolved_rtl,
        );
    }
}

pub(super) fn source_span_layout(
    source_spans: &[RichTextLineSpan],
    bounds: &[katana_ui_core::text_raster::PlatformTextGraphemeBounds],
    prefix_len: usize,
    resolved_rtl: bool,
) -> Vec<(usize, usize)> {
    let ranges = source_span_ranges(source_spans);
    let mut geometry = vec![None; source_spans.len()];
    for bound in bounds {
        let Some(source_start) = bound.byte_start.checked_sub(prefix_len) else {
            continue;
        };
        let source_end = bound.byte_end.saturating_sub(prefix_len);
        let overlaps = ranges
            .iter()
            .enumerate()
            .filter_map(|(index, range)| {
                let start = range.start.max(source_start);
                let end = range.end.min(source_end);
                (start < end).then(|| (index, end - start))
            })
            .collect::<Vec<_>>();
        assign_bound_geometry(&mut geometry, &overlaps, bound, resolved_rtl);
    }
    geometry
        .into_iter()
        .map(|range: Option<(usize, usize)>| {
            range.map_or((0, 0), |(start, end)| (start, end.saturating_sub(start)))
        })
        .collect()
}

pub(super) fn source_span_ranges(source_spans: &[RichTextLineSpan]) -> Vec<std::ops::Range<usize>> {
    let mut cursor = 0usize;
    source_spans
        .iter()
        .map(|span| {
            let start = cursor;
            cursor = cursor.saturating_add(span.text.len());
            start..cursor
        })
        .collect()
}

pub(super) fn assign_bound_geometry(
    geometry: &mut [Option<(usize, usize)>],
    overlaps: &[(usize, usize)],
    bound: &katana_ui_core::text_raster::PlatformTextGraphemeBounds,
    resolved_rtl: bool,
) {
    let start = super::super::text_runtime_paint::logical_origin(bound.x);
    let width = super::super::text_runtime_paint::logical_bound_extent(bound.width);
    let total_source_width = overlaps.iter().map(|(_, width)| *width).sum::<usize>();
    if total_source_width == 0 {
        return;
    }
    let mut consumed_source_width = 0usize;
    for (index, source_width) in overlaps {
        let before = width.saturating_mul(consumed_source_width) / total_source_width;
        consumed_source_width = consumed_source_width.saturating_add(*source_width);
        let after = width.saturating_mul(consumed_source_width) / total_source_width;
        let (part_start, part_end) = if resolved_rtl {
            (
                start.saturating_add(width.saturating_sub(after)),
                start.saturating_add(width.saturating_sub(before)),
            )
        } else {
            (start.saturating_add(before), start.saturating_add(after))
        };
        geometry[*index] = Some(match geometry[*index] {
            Some((current_start, current_end)) => {
                (current_start.min(part_start), current_end.max(part_end))
            }
            None => (part_start, part_end),
        });
    }
}

pub(super) fn fallback_rich_span_layout(
    renderer: &TextRenderer,
    source_spans: &[RichTextLineSpan],
) -> (Vec<(usize, usize)>, usize) {
    let mut cursor = 0usize;
    let layout = source_spans
        .iter()
        .map(|span| {
            let width = renderer.measure_width_rich(&span.text, span.style).max(1);
            let position = (cursor, width);
            cursor = cursor.saturating_add(width);
            position
        })
        .collect();
    (layout, cursor.max(1))
}
