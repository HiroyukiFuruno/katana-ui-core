use super::bidi_context::{bidi_context_for_fragment, fragment_has_strong_direction};
use super::{
    SpanTextRenderers, UiTextSpan, UiTreeTextMetrics, span_visible_part_bounds_with_edges,
};
use crate::raster_host::text::{RichTextBidiContext, RichTextLineSpan};
use crate::raster_host::ui_tree_canvas_text_line_width::span_rich_text_style;
use std::ops::Range;
use unicode_bidi::{BidiInfo, Level};

struct VisualPositionState {
    positioned: Vec<PositionedSpan>,
    cursor: isize,
    reorders_spans: bool,
    shaping_run_index: usize,
}

pub(in crate::raster_host) struct PositionedSpan {
    pub(in crate::raster_host) line_span_index: usize,
    pub(in crate::raster_host) shaping_run_index: usize,
    pub(in crate::raster_host) shaping_run_x: isize,
    pub(in crate::raster_host) span: UiTextSpan,
    pub(in crate::raster_host) x: isize,
    pub(in crate::raster_host) width: usize,
    source_range: Range<usize>,
    source_span_range: Range<usize>,
    pub(super) bidi_context: Option<RichTextBidiContext>,
    pub(in crate::raster_host) resolved_rtl: bool,
}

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

fn position_visual_runs(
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

fn position_visual_range(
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

fn fragments_for_range(
    line: &[UiTextSpan],
    visual_range: &Range<usize>,
    level: Level,
    x: isize,
) -> Vec<PositionedSpan> {
    let mut fragments = Vec::new();
    let mut source_start = 0;
    for (line_span_index, source_span) in line.iter().enumerate() {
        let source_end = source_start + source_span.text.len();
        let source_span_range = source_start..source_end;
        if let Some(fragment_range) = intersection(&source_span_range, visual_range) {
            let local = (fragment_range.start - source_start)..(fragment_range.end - source_start);
            let mut span = source_span.clone();
            span.text = source_span.text[local].to_owned();
            fragments.push(PositionedSpan {
                line_span_index,
                shaping_run_index: 0,
                shaping_run_x: x,
                span,
                x,
                width: 0,
                bidi_context: None,
                resolved_rtl: level.is_rtl(),
                source_range: fragment_range,
                source_span_range,
            });
        }
        source_start = source_end;
    }
    fragments.sort_by_key(|fragment| fragment.source_range.start);
    fragments
}

fn position_shaping_group(
    text: &str,
    metrics: UiTreeTextMetrics,
    renderers: SpanTextRenderers<'_>,
    levels: &[Level],
    visual_range: &Range<usize>,
    level: Level,
    mut group: Vec<PositionedSpan>,
    state: &mut VisualPositionState,
) {
    let shaping_run_x = state.cursor;
    let renderer = renderers.for_span(&group[0].span);
    let group_range = group[0].source_range.start..group[group.len() - 1].source_range.end;
    let context_range = if group
        .iter()
        .any(|fragment| fragment_has_strong_direction(&fragment.span.text))
    {
        visual_range.clone()
    } else {
        group_range
    };
    let bidi_context = bidi_context_for_fragment(text, levels, &context_range);
    let rich_spans = group
        .iter()
        .map(|fragment| {
            renderer.rich_line_span(
                fragment.span.text.clone(),
                span_rich_text_style(&fragment.span, metrics, 0),
            )
        })
        .collect::<Vec<RichTextLineSpan>>();
    let (layout, group_width) = renderer.measure_rich_span_layout_with_bidi_context(
        &rich_spans,
        bidi_context.as_ref(),
        level.is_rtl(),
    );
    for (fragment, (offset, width)) in group.iter_mut().zip(layout) {
        fragment.x = state.cursor.saturating_add(offset as isize);
        fragment.width = width;
        fragment.shaping_run_x = shaping_run_x;
        fragment.bidi_context = bidi_context.clone();
        fragment.shaping_run_index = state.shaping_run_index;
        fragment.resolved_rtl = level.is_rtl();
    }
    state.cursor = state.cursor.saturating_add(group_width as isize);
    state.positioned.extend(group);
    state.shaping_run_index = state.shaping_run_index.saturating_add(1);
}

fn split_shaping_groups(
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

fn intersection(left: &Range<usize>, right: &Range<usize>) -> Option<Range<usize>> {
    let start = left.start.max(right.start);
    let end = left.end.min(right.end);
    (start < end).then_some(start..end)
}

#[cfg(test)]
fn fragment_slice_range(
    text: &str,
    source_text: &str,
    fragment_range: &Range<usize>,
    source_start: usize,
) -> Option<Range<usize>> {
    let start = fragment_range.start.checked_sub(source_start)?;
    let end = fragment_range.end.checked_sub(source_start)?;
    (text.is_char_boundary(fragment_range.start)
        && text.is_char_boundary(fragment_range.end)
        && source_text.is_char_boundary(start)
        && source_text.is_char_boundary(end))
    .then_some(start..end)
}

pub(super) fn is_code(span: &UiTextSpan) -> bool {
    span.style.monospace || span.style.inline_code
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster_host::text::TextRenderer;
    use katana_ui_core::facade::UiCoreFacade;
    use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTextSpanStyle};
    use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn fragment_slices_require_global_and_local_utf8_boundaries() {
        assert_eq!(Some(0..2), fragment_slice_range("abc", "bc", &(1..3), 1),);
        assert_eq!(
            None,
            fragment_slice_range("あ", "あ", &(1..3), 0),
            "the global range must start at a character boundary",
        );
        assert_eq!(
            None,
            fragment_slice_range("abc", "あ", &(1..3), 1),
            "the source span range must end at a character boundary",
        );
        assert_eq!(
            None,
            fragment_slice_range("abc", "bc", &(0..1), 1),
            "the fragment must remain within its source span",
        );
    }

    #[test]
    fn split_grapheme_fragments_share_a_shaping_group() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let fragments = vec![
            positioned_fragment(0, "e", 0..1),
            positioned_fragment(1, "\u{0301}", 1..3),
        ];

        let groups = split_shaping_groups(fragments, SpanTextRenderers::new(&renderer, &renderer));

        assert_eq!(1, groups.len());
        assert_eq!(2, groups[0].len());
    }

    #[test]
    fn zwj_fragments_share_a_shaping_group() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let fragments = vec![
            positioned_fragment(0, "\u{1f469}", 0..4),
            positioned_fragment(1, "\u{200d}", 4..7),
            positioned_fragment(2, "\u{1f4bb}", 7..11),
        ];

        let groups = split_shaping_groups(fragments, SpanTextRenderers::new(&renderer, &renderer));

        assert_eq!(1, groups.len());
        assert_eq!(3, groups[0].len());
    }

    #[test]
    fn empty_mixed_line_has_no_positioned_bidi_fragments() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let body_renderer = TextRenderer::load(&facade, "body");
        let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::CandidateChain,
        );
        let line = vec![
            UiTextSpan::plain(""),
            UiTextSpan {
                text: String::new(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ];
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));
        assert!(
            visual_span_positions(
                SpanTextRenderers::new(&body_renderer, &code_renderer),
                &line,
                metrics,
                0,
            )
            .is_none()
        );
    }

    #[test]
    fn ltr_mixed_line_has_no_positioned_bidi_fragments() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let body_renderer = TextRenderer::load(&facade, "body");
        let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::CandidateChain,
        );
        let line = vec![
            UiTextSpan::plain("plain "),
            UiTextSpan {
                text: "code".to_owned(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ];
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

        assert!(
            visual_span_positions(
                SpanTextRenderers::new(&body_renderer, &code_renderer),
                &line,
                metrics,
                0,
            )
            .is_none()
        );
    }

    #[test]
    fn whitespace_bounded_span_uses_renderer_visible_bounds() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let mut fragment = positioned_fragment(0, " code ", 0..6);
        fragment.width = 64;
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

        let (start, end) = fragment.visible_part_bounds(
            SpanTextRenderers::new(&renderer, &renderer),
            metrics,
            false,
        );

        assert!(start <= end);
    }

    #[test]
    fn combined_grapheme_fragments_keep_individual_visual_geometry() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let renderer = TextRenderer::load(&facade, "body");
        let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::CandidateChain,
        );
        let line = combined_grapheme_line();
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

        let positioned = visual_span_positions(
            SpanTextRenderers::new(&renderer, &code_renderer),
            &line,
            metrics,
            0,
        )
        .expect("mixed bidi/code line must use visual span geometry");
        let base = positioned
            .iter()
            .find(|span| span.line_span_index == 1)
            .expect("base fragment geometry");
        let combining = positioned
            .iter()
            .find(|span| span.line_span_index == 2)
            .expect("combining fragment geometry");

        assert_combined_fragments_are_visually_distinct(base, combining);
    }

    fn assert_combined_fragments_are_visually_distinct(
        base: &PositionedSpan,
        combining: &PositionedSpan,
    ) {
        assert_eq!(base.shaping_run_index, combining.shaping_run_index);
        assert!(base.width > 0 && combining.width > 0);
        let base_precedes_combining = base.x.saturating_add(base.width as isize) <= combining.x;
        let combining_precedes_base =
            combining.x.saturating_add(combining.width as isize) <= base.x;
        assert!(
            base_precedes_combining || combining_precedes_base,
            "styled fragments inside one grapheme must retain distinct decoration and link ranges"
        );
    }

    fn combined_grapheme_line() -> Vec<UiTextSpan> {
        vec![
            UiTextSpan::plain("\u{05d0}"),
            UiTextSpan {
                text: "e".to_owned(),
                style: UiTextSpanStyle {
                    underline: true,
                    highlight: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
            UiTextSpan {
                text: "\u{0301}".to_owned(),
                style: UiTextSpanStyle::default(),
                link_target: "https://example.test/combining".to_owned(),
            },
            UiTextSpan {
                text: "x".to_owned(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ]
    }

    #[test]
    fn neutral_inline_code_group_keeps_rtl_context_when_body_shares_its_visual_range() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let body_renderer = TextRenderer::load(&facade, "body");
        let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::CandidateChain,
        );
        let line = vec![
            UiTextSpan::plain("אבג "),
            UiTextSpan {
                text: "(".to_owned(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ];
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

        let positioned = visual_span_positions(
            SpanTextRenderers::new(&body_renderer, &code_renderer),
            &line,
            metrics,
            0,
        )
        .expect("mixed bidi/code line must use visual span geometry");
        let code = positioned
            .iter()
            .find(|span| span.line_span_index == 1)
            .expect("inline-code fragment geometry");
        assert_eq!(
            Some("\u{2067}".to_owned()),
            code.bidi_context
                .as_ref()
                .map(|context| context.prefix.clone())
        );
        assert_eq!(
            Some("\u{2069}".to_owned()),
            code.bidi_context
                .as_ref()
                .map(|context| context.suffix.clone())
        );
        assert!(
            code.resolved_rtl,
            "the full visual run must retain its RTL level"
        );
    }

    #[test]
    fn inline_code_group_keeps_rlo_context_when_controls_are_in_adjacent_spans() {
        let facade = UiCoreFacade::new(ThemeSnapshot::dark());
        let body_renderer = TextRenderer::load(&facade, "body");
        let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::CandidateChain,
        );
        let line = vec![
            UiTextSpan::plain("\u{202e}A"),
            UiTextSpan {
                text: "CODE".to_owned(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    monospace: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
            UiTextSpan::plain("Z\u{202c}"),
        ];
        let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

        let positioned = visual_span_positions(
            SpanTextRenderers::new(&body_renderer, &code_renderer),
            &line,
            metrics,
            0,
        )
        .expect("split RLO inline-code line must use visual span geometry");
        let code = positioned
            .iter()
            .find(|span| span.line_span_index == 1)
            .expect("inline-code fragment geometry");

        assert_rlo_inline_code_context(code);
    }

    fn assert_rlo_inline_code_context(code: &PositionedSpan) {
        assert_eq!("CODE", code.span.text);
        assert_eq!(
            Some("\u{202e}".to_owned()),
            code.bidi_context
                .as_ref()
                .map(|context| context.prefix.clone())
        );
        assert_eq!(
            Some("\u{202c}".to_owned()),
            code.bidi_context
                .as_ref()
                .map(|context| context.suffix.clone())
        );
        assert!(
            code.resolved_rtl,
            "the code fragment must retain the RLO level"
        );
    }

    fn positioned_fragment(
        line_span_index: usize,
        text: &str,
        source_range: Range<usize>,
    ) -> PositionedSpan {
        PositionedSpan {
            line_span_index,
            shaping_run_index: 0,
            shaping_run_x: 0,
            span: UiTextSpan::plain(text),
            x: 0,
            width: 0,
            bidi_context: None,
            resolved_rtl: false,
            source_span_range: source_range.clone(),
            source_range,
        }
    }
}
