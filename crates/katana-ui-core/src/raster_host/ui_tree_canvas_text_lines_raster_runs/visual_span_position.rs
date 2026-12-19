use super::{
    BidiInfo, Level, PositionedSpan, Range, SpanTextRenderers, UiTextSpan, UiTreeTextMetrics,
    VisualPositionState, fragments_for_range, position_shaping_group,
    span_visible_part_bounds_with_edges,
};

impl PositionedSpan {
    pub(in crate::raster_host) fn visible_part_bounds(
        &self,
        renderers: SpanTextRenderers<'_>,
        metrics: UiTreeTextMetrics,
        preserve_whitespace: bool,
    ) -> (usize, usize) {
        if !self
            .span
            .text
            .chars()
            .next()
            .is_some_and(char::is_whitespace)
            && !self
                .span
                .text
                .chars()
                .next_back()
                .is_some_and(char::is_whitespace)
        {
            return (0, self.width);
        }
        span_visible_part_bounds_with_edges(
            renderers,
            &self.span,
            metrics,
            preserve_whitespace,
            self.source_range.start == self.source_span_range.start,
            self.source_range.end == self.source_span_range.end,
        )
    }
}

pub(in crate::raster_host) fn visual_span_positions(
    renderers: SpanTextRenderers<'_>,
    line: &[UiTextSpan],
    metrics: UiTreeTextMetrics,
    x: isize,
) -> Option<Vec<PositionedSpan>> {
    if !renderers.has_independent_code_raster_config() {
        return None;
    }
    if !line.iter().any(is_code) || !line.iter().any(|span| !is_code(span)) {
        return None;
    }
    let text = line
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>();
    let bidi = BidiInfo::new(&text, None);
    if bidi.paragraphs.is_empty() {
        return None;
    }
    let mut state = VisualPositionState {
        positioned: Vec::new(),
        cursor: x,
        reorders_spans: false,
        shaping_run_index: 0,
    };
    for paragraph in &bidi.paragraphs {
        let (levels, visual_ranges) = bidi.visual_runs(paragraph, paragraph.range.clone());
        position_visual_runs(
            &text,
            line,
            metrics,
            renderers,
            &levels,
            visual_ranges,
            &mut state,
        );
    }
    if !state.reorders_spans {
        return None;
    }
    state
        .positioned
        .sort_by_key(|fragment| fragment.source_range.start);
    (!state.positioned.is_empty()).then_some(state.positioned)
}

pub(super) fn position_visual_runs(
    text: &str,
    line: &[UiTextSpan],
    metrics: UiTreeTextMetrics,
    renderers: SpanTextRenderers<'_>,
    levels: &[Level],
    visual_ranges: Vec<Range<usize>>,
    state: &mut VisualPositionState,
) {
    state.reorders_spans |= visual_ranges
        .windows(2)
        .any(|ranges| ranges[1].start < ranges[0].start)
        || visual_ranges
            .iter()
            .any(|range| levels.get(range.start).is_some_and(Level::is_rtl));
    for visual_range in visual_ranges {
        position_visual_range(text, line, metrics, renderers, levels, visual_range, state);
    }
}

pub(super) fn position_visual_range(
    text: &str,
    line: &[UiTextSpan],
    metrics: UiTreeTextMetrics,
    renderers: SpanTextRenderers<'_>,
    levels: &[Level],
    visual_range: Range<usize>,
    state: &mut VisualPositionState,
) {
    /* WHY: unicode-bidi が同じ本文の levels から生成した範囲なので、始点は必ず存在する。 */
    let level = levels[visual_range.start];
    let mut groups = split_shaping_groups(
        fragments_for_range(line, &visual_range, level, state.cursor),
        renderers,
    );
    if level.is_rtl() {
        groups.reverse();
    }
    for group in groups {
        position_shaping_group(
            text,
            metrics,
            renderers,
            levels,
            &visual_range,
            level,
            group,
            state,
        );
    }
}

pub(super) fn split_shaping_groups(
    fragments: Vec<PositionedSpan>,
    renderers: SpanTextRenderers<'_>,
) -> Vec<Vec<PositionedSpan>> {
    let mut groups: Vec<Vec<PositionedSpan>> = Vec::new();
    for fragment in fragments {
        let renderer = renderers.for_span(&fragment.span);
        if let Some(group) = groups.last_mut()
            && group.last().is_some_and(|previous: &PositionedSpan| {
                std::ptr::eq(renderers.for_span(&previous.span), renderer)
                    && previous.source_range.end == fragment.source_range.start
            })
        {
            group.push(fragment);
        } else {
            groups.push(vec![fragment]);
        }
    }
    groups
}

pub(in super::super) fn is_code(span: &UiTextSpan) -> bool {
    span.style.monospace || span.style.inline_code
}
