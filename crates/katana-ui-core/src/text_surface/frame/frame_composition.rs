use super::{
    TextAreaState, TextSurfaceAccessibilityTreeInput, TextSurfaceFrameInput,
    TextSurfaceFrameRecord, TextSurfaceGutter, TextSurfaceLayout, TextSurfacePreeditFrame,
    TextSurfaceSelectionFrame, TextSurfaceState, UiRect, UiTextCaretPosition, UiTextSelectionRange,
    accessibility_tree, annotation_frames, gutter_frames,
};

impl TextSurfaceFrameRecord {
    #[must_use]
    pub(crate) fn new(input: TextSurfaceFrameInput<'_>) -> Self {
        let active_row = input
            .layout
            .logical_row_for_byte_offset(input.state.text_area.caret);
        let hovered_rows = resolved_hovered_rows(input.layout, input.gutter);
        let accessibility = accessibility_frame(&input, active_row, hovered_rows.clone());
        let TextSurfaceFrameInput {
            layout,
            viewport,
            state,
            caret_affinity,
            annotations,
            gutter,
            gutter_width,
            surface_bounds,
            viewport_bounds,
            ..
        } = input;
        Self {
            layout_identity: layout.identity.clone(),
            content_bounds: layout.content_bounds,
            surface_bounds,
            viewport_bounds,
            viewport,
            visible_logical_rows: layout.visible_logical_rows(viewport_bounds),
            caret: state.text_area.caret,
            selection_start: state.text_area.selection.start,
            selection_end: state.text_area.selection.end,
            selection: selection_frame(layout, state, caret_affinity, viewport_bounds),
            preedit: preedit_frame(layout, &state.text_area),
            annotations: annotation_frames(layout, annotations),
            gutter: gutter_frames(
                layout,
                gutter,
                gutter_width,
                active_row,
                hovered_rows.clone(),
            ),
            accessibility,
        }
    }
}

pub(super) fn accessibility_frame(
    input: &TextSurfaceFrameInput<'_>,
    active_row: Option<usize>,
    hovered_rows: Vec<usize>,
) -> super::super::accessibility::TextSurfaceAccessibilityTree {
    accessibility_tree(TextSurfaceAccessibilityTreeInput {
        layout: input.layout,
        state: &input.state.text_area,
        label: input.label.clone(),
        labels: input.accessibility_actions,
        context_target_label: input.context_target_label,
        disabled_reason: input.disabled_reason.clone(),
        gutter: input.gutter,
        gutter_width: input.gutter_width,
        surface_bounds: input.surface_bounds,
        active_row,
        hovered_rows,
    })
}

pub(super) fn resolved_hovered_rows(
    layout: &TextSurfaceLayout,
    gutter: Option<&TextSurfaceGutter>,
) -> Vec<usize> {
    let Some(gutter) = gutter else {
        return Vec::new();
    };
    let Some(controlled) = &gutter.controlled_automatic else {
        return Vec::new();
    };
    let mut rows: Vec<usize> = controlled
        .hovered_rows
        .iter()
        .copied()
        .filter(|row| layout.has_logical_row(*row))
        .collect();
    rows.sort_unstable();
    rows.dedup();
    rows
}

pub(super) fn preedit_frame(
    layout: &TextSurfaceLayout,
    state: &TextAreaState,
) -> Option<TextSurfacePreeditFrame> {
    let composition = state.composition.as_ref()?;
    let layout_composition = layout.composition_model()?;
    (layout_composition.source_start == state.selection.start
        && layout_composition.source_end == state.selection.end
        && layout_composition.preedit == composition.preedit)
        .then(|| TextSurfacePreeditFrame {
            text: layout_composition.preedit.clone(),
            range: layout_composition.preedit_range,
            rects: layout.selection_rects(layout_composition.preedit_range),
            caret: layout.caret_rect(layout_composition.caret_range),
        })
}

pub(super) fn selection_frame(
    layout: &TextSurfaceLayout,
    state: &TextSurfaceState,
    caret_affinity: Option<UiTextCaretPosition>,
    viewport_bounds: UiRect,
) -> TextSurfaceSelectionFrame {
    let range = layout.grapheme_range_for_byte_offsets(
        state.text_area.selection.start,
        state.text_area.selection.end,
    );
    TextSurfaceSelectionFrame {
        range,
        rects: layout
            .selection_rects(range)
            .into_iter()
            .map(|bounds| clip_to_viewport(bounds, viewport_bounds))
            .filter(|bounds| bounds.width > 0 && bounds.height > 0)
            .collect(),
        caret: layout.caret_rect_with_affinity(
            UiTextSelectionRange::caret(range.caret_position()),
            caret_affinity,
        ),
    }
}

pub(super) fn clip_to_viewport(bounds: UiRect, viewport: UiRect) -> UiRect {
    let left = i64::from(bounds.x).max(i64::from(viewport.x));
    let top = i64::from(bounds.y).max(i64::from(viewport.y));
    let right = (i64::from(bounds.x) + i64::from(bounds.width))
        .min(i64::from(viewport.x) + i64::from(viewport.width));
    let bottom = (i64::from(bounds.y) + i64::from(bounds.height))
        .min(i64::from(viewport.y) + i64::from(viewport.height));
    UiRect::new(
        left as i32,
        top as i32,
        u32::try_from((right - left).max(0)).unwrap_or_default(),
        u32::try_from((bottom - top).max(0)).unwrap_or_default(),
    )
}
