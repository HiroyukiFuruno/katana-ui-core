use super::{
    AXIS_PRESET_INDEX, Block, Canvas, GAP_PRESET_INDEX, HANDLE_HEIGHT, HANDLE_PRESET_INDEX,
    LEFT_WIDTH, LayoutRect, PANEL_HEIGHT, PANEL_WIDTH, PANEL_X, PANEL_Y, Rect, SPLIT_BLOCK_COUNT,
    ScenarioContext, TextRenderer, VERTICAL_HANDLE_Y, VisualPalette, clamp_marker_width, common,
    left_width_for, m, split_pane_labels,
};

pub(in super::super) fn split_pane(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.has_widget_action()
        || scenario.screen_state.has_settings_override()
        || scenario.screen_state.live.split_pane.focused()
        || scenario.screen_state.live.split_pane.hovered()
        || scenario.screen_state.live.split_pane.dragging()
        || scenario.screen_state.live.split_pane.resized()
    {
        common::SUCCESS
    } else {
        palette.accent
    };
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "SplitPane",
        &split_blocks(palette, scenario, accent),
        &split_pane_labels::split_labels(palette, scenario),
    );
    split_pane_labels::draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn split_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; SPLIT_BLOCK_COUNT] {
    if scenario.preset_index == AXIS_PRESET_INDEX {
        return vertical_blocks(palette, accent);
    }
    horizontal_blocks(palette, scenario, accent)
}

pub(super) fn horizontal_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    accent: u32,
) -> [Block; SPLIT_BLOCK_COUNT] {
    let left_width = left_width_for(scenario);
    let handle_width = handle_width_for(scenario);
    let right_x = PANEL_X + left_width + handle_width;
    [
        Block::outlined(PANEL_X, PANEL_Y, left_width, PANEL_HEIGHT, palette.surface),
        Block::new(
            PANEL_X + left_width,
            PANEL_Y,
            handle_width,
            HANDLE_HEIGHT,
            accent,
        ),
        Block::outlined(
            right_x,
            PANEL_Y,
            PANEL_WIDTH - left_width - handle_width,
            PANEL_HEIGHT,
            palette.surface,
        ),
        Block::new(
            PANEL_X + m::PX_10,
            PANEL_Y + m::PX_18,
            m::PX_48,
            m::PX_8,
            palette.panel,
        ),
        Block::new(
            right_x + m::PX_12,
            PANEL_Y + m::PX_18,
            m::PX_58,
            m::PX_8,
            common::TOKEN,
        ),
        Block::new(
            PANEL_X + left_width.saturating_sub(m::PX_12),
            PANEL_Y + m::PX_8,
            clamp_marker_width(scenario),
            PANEL_HEIGHT - m::PX_16,
            common::DANGER,
        ),
    ]
}

pub(super) fn vertical_blocks(palette: &VisualPalette, accent: u32) -> [Block; SPLIT_BLOCK_COUNT] {
    [
        Block::outlined(PANEL_X, PANEL_Y, PANEL_WIDTH, m::PX_26, palette.surface),
        Block::new(PANEL_X, VERTICAL_HANDLE_Y, PANEL_WIDTH, m::PX_6, accent),
        Block::outlined(
            PANEL_X,
            VERTICAL_HANDLE_Y + m::PX_6,
            PANEL_WIDTH,
            m::PX_24,
            palette.surface,
        ),
        Block::new(
            PANEL_X + m::PX_18,
            PANEL_Y + m::PX_10,
            m::PX_64,
            m::PX_8,
            palette.panel,
        ),
        Block::new(
            PANEL_X + m::PX_18,
            VERTICAL_HANDLE_Y + m::PX_14,
            m::PX_72,
            m::PX_8,
            common::TOKEN,
        ),
        Block::new(
            PANEL_X + PANEL_WIDTH - m::PX_28,
            PANEL_Y + m::PX_8,
            m::PX_12,
            m::PX_40,
            common::DANGER,
        ),
    ]
}

pub(super) fn handle_width_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.live.split_pane.focused()
        || scenario.screen_state.live.split_pane.hovered()
        || scenario.screen_state.live.split_pane.dragging()
    {
        return m::PX_10;
    }
    if scenario.preset_index == GAP_PRESET_INDEX {
        return m::PX_14;
    }
    if scenario.preset_index == HANDLE_PRESET_INDEX {
        return m::PX_12;
    }
    m::PX_6
}

pub(in super::super) fn handle_drag_rect(origin_x: usize, origin_y: usize) -> LayoutRect {
    LayoutRect::new(
        origin_x + PANEL_X + LEFT_WIDTH,
        origin_y + PANEL_Y,
        m::PX_10,
        HANDLE_HEIGHT,
    )
}
