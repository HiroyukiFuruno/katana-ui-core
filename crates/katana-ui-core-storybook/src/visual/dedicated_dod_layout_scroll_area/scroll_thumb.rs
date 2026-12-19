use super::{
    Block, CONTENT_HEIGHT, CONTENT_WIDTH, CONTENT_X, CONTENT_Y, Canvas, LABEL_X,
    MAX_RENDERED_OFFSET, PanelScrollRegion, SCROLL_AREA_FRAME_HEIGHT, SCROLL_CHROME_BLOCK_COUNT,
    SCROLL_LABEL_COUNT, SCROLL_PRESET_INDEX, SCROLL_PRESET_OFFSET, SCROLLBAR_HEIGHT,
    SCROLLBAR_PRESET_INDEX, SCROLLBAR_WIDTH, SCROLLBAR_X, SCROLLBAR_Y, ScenarioContext,
    THEME_SCROLL_PRESET_INDEX, TextRenderer, TextSpec, VIEWPORT_HEIGHT, VIEWPORT_WIDTH, VIEWPORT_X,
    VIEWPORT_Y, VisualPalette, common, content_clip_rect, m, scroll_content_blocks, status,
};

pub(in super::super) fn scroll_area(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let accent = if scenario.screen_state.has_settings_override()
        || scenario.screen_state.live.scroll_area.hovered()
        || scenario.screen_state.live.scroll_area.focused()
        || scenario.screen_state.live.scroll_area.dragging()
        || scenario.screen_state.live.scroll_area.resized()
        || scenario.screen_state.live.scroll_area.offset_y() > 0
    {
        common::SUCCESS
    } else {
        palette.accent
    };
    common::frame_with_height(
        canvas,
        text,
        palette,
        x,
        y,
        SCROLL_AREA_FRAME_HEIGHT,
        "ScrollArea layout",
    );
    common::draw_blocks(
        canvas,
        palette,
        x,
        y,
        &scroll_chrome_blocks(palette, scenario),
    );
    let clip = content_clip_rect(x, y);
    canvas.with_clip(clip.x, clip.y, clip.width, clip.height, &mut |canvas| {
        common::draw_blocks(
            canvas,
            palette,
            x,
            y,
            &scroll_content_blocks(palette, scenario, accent),
        );
    });
    common::draw_labels(canvas, text, x, y, &scroll_labels(palette, scenario));
    status::draw(canvas, text, palette, scenario, x, y);
}

pub(super) fn scroll_chrome_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; SCROLL_CHROME_BLOCK_COUNT] {
    [
        Block::outlined(
            VIEWPORT_X,
            VIEWPORT_Y,
            VIEWPORT_WIDTH,
            VIEWPORT_HEIGHT,
            palette.surface,
        ),
        Block::outlined(
            CONTENT_X,
            CONTENT_Y,
            CONTENT_WIDTH,
            CONTENT_HEIGHT,
            palette.background,
        ),
        Block::new(
            SCROLLBAR_X,
            SCROLLBAR_Y,
            SCROLLBAR_WIDTH,
            SCROLLBAR_HEIGHT,
            palette.panel,
        ),
        Block::new(
            SCROLLBAR_X,
            thumb_y_for(scenario),
            SCROLLBAR_WIDTH,
            thumb_height_for(scenario),
            common::PURPLE,
        ),
    ]
}

pub(super) fn scroll_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; SCROLL_LABEL_COUNT] {
    [
        TextSpec::new(
            LABEL_X,
            m::PX_42,
            m::FONT_9,
            palette.text,
            scroll_preset_label(scenario),
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_58,
            m::FONT_8,
            palette.muted,
            "viewport clips content",
        ),
        TextSpec::new(
            LABEL_X,
            m::PX_74,
            m::FONT_8,
            palette.muted,
            "scrollbar is part of UI",
        ),
        TextSpec::new(m::PX_42, m::PX_54, m::FONT_8, palette.background, "row 01"),
    ]
}

pub(super) fn scroll_offset_for(scenario: ScenarioContext<'_>) -> usize {
    let story_offset = scenario.screen_state.live.scroll_area.offset_y() as usize;
    let scenario_offset = story_offset
        + scenario
            .panel_scroll
            .offset(PanelScrollRegion::Preview)
            .min(MAX_RENDERED_OFFSET);
    if scenario.preset_index == SCROLL_PRESET_INDEX {
        return scenario_offset + SCROLL_PRESET_OFFSET;
    }
    scenario_offset
}

pub(super) fn thumb_y_for(scenario: ScenarioContext<'_>) -> usize {
    let offset = scroll_offset_for(scenario).min(MAX_RENDERED_OFFSET);
    SCROLLBAR_Y + offset
}

pub(super) fn thumb_height_for(scenario: ScenarioContext<'_>) -> usize {
    if scenario.screen_state.live.scroll_area.resized() {
        return m::PX_12;
    }
    if scenario.preset_index == SCROLLBAR_PRESET_INDEX {
        return m::PX_28;
    }
    m::PX_18
}

pub(in super::super) fn scroll_preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    match scenario.preset_index {
        SCROLL_PRESET_INDEX => "scroll offset",
        SCROLLBAR_PRESET_INDEX => "scrollbar thumb",
        THEME_SCROLL_PRESET_INDEX => "theme scroll",
        _ => "viewport",
    }
}
