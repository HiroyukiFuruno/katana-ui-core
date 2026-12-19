use super::{
    ANCHOR_HEIGHT, ANCHOR_WIDTH, ANCHOR_X, ANCHOR_Y, AUTO_FLIP_PRESET_INDEX, BASE_PANEL_X,
    BASE_PANEL_Y, BLOCK_COUNT, Block, Canvas, FIRST_LABEL_Y_OFFSET, FLIPPED_PANEL_Y,
    FOCUS_HANDLING_PRESET_INDEX, LABEL_COUNT, LABEL_GAP, LABEL_X_OFFSET, OFFSET_WIDTH_PRESET_INDEX,
    OUTSIDE_ESCAPE_PRESET_INDEX, PANEL_HEIGHT, PANEL_WIDTH, PLACEMENT_PANEL_X,
    PLACEMENT_PRESET_INDEX, POINTER_SIZE, POINTER_X_OFFSET, POINTER_Y, Rect,
    SLOT_CONTENT_PRESET_INDEX, ScenarioContext, TextRenderer, TextSpec, VisualPalette,
    WIDE_PANEL_WIDTH, common, draw_status, m, slot_label,
};

pub(in super::super) fn popover(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Popover",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
    draw_status(canvas, text, palette, scenario, x, y);
    common::chip(
        canvas,
        text,
        palette,
        Rect::new(x + ANCHOR_X, y + ANCHOR_Y, ANCHOR_WIDTH, ANCHOR_HEIGHT),
        "anchor",
        palette.accent,
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::outlined(
            panel_x(scenario),
            panel_y(scenario),
            panel_width(scenario),
            PANEL_HEIGHT,
            panel_fill(palette, scenario),
        ),
        Block::new(
            panel_x(scenario) - POINTER_X_OFFSET,
            POINTER_Y,
            POINTER_SIZE,
            POINTER_SIZE,
            pointer_fill(palette, scenario),
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            panel_x(scenario) + LABEL_X_OFFSET,
            panel_y(scenario) + FIRST_LABEL_Y_OFFSET,
            m::FONT_9,
            label_color(palette, scenario),
            placement_label(scenario),
        ),
        TextSpec::new(
            panel_x(scenario) + LABEL_X_OFFSET,
            panel_y(scenario) + FIRST_LABEL_Y_OFFSET + LABEL_GAP,
            m::FONT_9,
            label_color(palette, scenario),
            close_label(scenario),
        ),
        TextSpec::new(
            panel_x(scenario) + LABEL_X_OFFSET,
            panel_y(scenario) + FIRST_LABEL_Y_OFFSET + LABEL_GAP + LABEL_GAP,
            m::FONT_9,
            label_color(palette, scenario),
            slot_label(scenario),
        ),
    ]
}

pub(super) fn panel_x(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PLACEMENT_PRESET_INDEX {
        return PLACEMENT_PANEL_X;
    }
    BASE_PANEL_X
}

pub(super) fn panel_y(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == AUTO_FLIP_PRESET_INDEX {
        return FLIPPED_PANEL_Y;
    }
    BASE_PANEL_Y
}

pub(super) fn panel_width(scenario: ScenarioContext<'_>) -> usize {
    if matches!(
        scenario.preset_index,
        OFFSET_WIDTH_PRESET_INDEX | SLOT_CONTENT_PRESET_INDEX
    ) {
        return WIDE_PANEL_WIDTH;
    }
    PANEL_WIDTH
}

pub(super) fn panel_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        return common::WARN;
    }
    if scenario.screen_state.has_widget_action() {
        return palette.accent;
    }
    if scenario.preset_index == OUTSIDE_ESCAPE_PRESET_INDEX {
        return common::DANGER;
    }
    if scenario.preset_index == SLOT_CONTENT_PRESET_INDEX {
        return common::SUCCESS;
    }
    if scenario.preset_index == AUTO_FLIP_PRESET_INDEX {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn pointer_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if matches!(
        scenario.preset_index,
        PLACEMENT_PRESET_INDEX | FOCUS_HANDLING_PRESET_INDEX
    ) {
        return common::TOKEN;
    }
    panel_fill(palette, scenario)
}

pub(super) fn label_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_widget_action() {
        return palette.background;
    }
    palette.muted
}

pub(super) fn placement_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PLACEMENT_PRESET_INDEX {
        return "placement: bottom-start";
    }
    "placement: right + offset 12"
}

pub(super) fn close_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == OUTSIDE_ESCAPE_PRESET_INDEX {
        return "outside + Esc -> close";
    }
    if scenario.preset_index == AUTO_FLIP_PRESET_INDEX {
        return "auto flip -> top-start";
    }
    "outside click -> close"
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}
