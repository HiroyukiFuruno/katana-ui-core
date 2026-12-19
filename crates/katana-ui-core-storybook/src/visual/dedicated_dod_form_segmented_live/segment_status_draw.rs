use super::{
    Canvas, DEFAULT_SEGMENT_INDEX, DISABLED, DISABLED_SEGMENT_INDEX, SEGMENT_HEIGHT,
    SEGMENT_MARKER_HEIGHT, SEGMENT_WIDTH, SEGMENT_X, SEGMENT_Y, SELECTED_SEGMENT_INDEX,
    ScenarioContext, SegmentRender, TEXT_X, TextRenderer, TextVerticalBox, VisualPalette, common,
    draw_status, m,
};

pub(in super::super) fn segmented(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "SegmentedToggle");
    draw_segments(canvas, text, palette, scenario, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_segments(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let selected = selected_segment(scenario);
    let disabled_index = if scenario.preset_index == m::PX_2 {
        Some(DISABLED_SEGMENT_INDEX)
    } else {
        None
    };
    let themed = scenario.preset_index == m::PX_3;
    for (index, label) in ["Preview", "Code", "Diff"].into_iter().enumerate() {
        draw_segment(
            canvas,
            text,
            palette,
            SegmentRender {
                label,
                index,
                selected,
                disabled: disabled_index == Some(index),
                themed,
                origin_x: x,
                origin_y: y,
            },
        );
    }
}

pub(super) fn selected_segment(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.has_widget_action() || scenario.preset_index == m::PX_1 {
        return SELECTED_SEGMENT_INDEX;
    }
    DEFAULT_SEGMENT_INDEX
}

pub(super) fn draw_segment(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    segment: SegmentRender<'_>,
) {
    let row_x = segment.origin_x + SEGMENT_X + segment.index * SEGMENT_WIDTH;
    let active = segment.index == segment.selected;
    canvas.fill_rect(
        row_x,
        segment.origin_y + SEGMENT_Y,
        SEGMENT_WIDTH,
        SEGMENT_HEIGHT,
        segment_fill(palette, active, segment.disabled),
    );
    let border = if segment.themed {
        palette.accent
    } else {
        palette.border
    };
    canvas.stroke_rect(
        row_x,
        segment.origin_y + SEGMENT_Y,
        SEGMENT_WIDTH,
        SEGMENT_HEIGHT,
        border,
    );
    if active {
        let marker = if segment.themed {
            palette.accent
        } else {
            common::WARN
        };
        canvas.fill_rect(
            row_x,
            segment.origin_y + SEGMENT_Y + SEGMENT_HEIGHT - SEGMENT_MARKER_HEIGHT,
            SEGMENT_WIDTH,
            SEGMENT_MARKER_HEIGHT,
            marker,
        );
    }
    let text_color = if segment.disabled {
        palette.muted
    } else {
        palette.text
    };
    text.draw_centered(
        canvas,
        segment.label,
        row_x + TEXT_X,
        TextVerticalBox::new(segment.origin_y + SEGMENT_Y, SEGMENT_HEIGHT as f32),
        m::FONT_9,
        text_color,
    );
}

pub(super) fn segment_fill(palette: &VisualPalette, active: bool, disabled: bool) -> u32 {
    if disabled {
        return DISABLED;
    }
    if active {
        return palette.accent;
    }
    palette.panel
}

pub(super) fn status_action(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}

pub(super) fn status_event(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_event == "none" {
        return "event ready";
    }
    scenario.screen_state.last_event
}

pub(super) fn status_state(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.state_label == "idle" {
        return "selected=none";
    }
    scenario.screen_state.state_label
}
