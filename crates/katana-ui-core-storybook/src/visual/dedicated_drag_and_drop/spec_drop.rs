use super::{
    BLOCK_COUNT, Block, CARD_TEXT_Y_OFFSET, Canvas, INDICATOR_HEIGHT, INDICATOR_WIDTH, INDICATOR_X,
    INDICATOR_Y, LABEL_COUNT, PATH_HEIGHT, PATH_WIDTH, PATH_X, PATH_Y, RAIL_HEIGHT, RAIL_WIDTH,
    RAIL_X, RAIL_Y, Rect, SOURCE_HEIGHT, SOURCE_WIDTH, SOURCE_X, SOURCE_Y, STATE_STATUS_X,
    STATUS_GAP, STATUS_X, STATUS_Y, SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X,
    SURFACE_TOKEN_Y, ScenarioContext, TARGET_HEIGHT, TARGET_TEXT_Y_OFFSET, TARGET_WIDTH, TARGET_X,
    TARGET_Y, TEXT_X_OFFSET, TOKEN_TEXT_Y_OFFSET, TextRenderer, TextSpec, VisualPalette, common,
    indicator_fill, m, mode_label, payload_label, rail_fill, source_fill, state_label, target_fill,
    target_label,
};

pub(in super::super) fn drag_and_drop(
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
        "Drag and drop",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::outlined(
            SOURCE_X,
            SOURCE_Y,
            SOURCE_WIDTH,
            SOURCE_HEIGHT,
            source_fill(palette, scenario),
        ),
        Block::outlined(
            TARGET_X,
            TARGET_Y,
            TARGET_WIDTH,
            TARGET_HEIGHT,
            target_fill(palette, scenario),
        ),
        Block::new(PATH_X, PATH_Y, PATH_WIDTH, PATH_HEIGHT, palette.accent),
        Block::new(
            INDICATOR_X,
            INDICATOR_Y,
            INDICATOR_WIDTH,
            INDICATOR_HEIGHT,
            indicator_fill(palette, scenario),
        ),
        Block::outlined(
            RAIL_X,
            RAIL_Y,
            RAIL_WIDTH,
            RAIL_HEIGHT,
            rail_fill(palette, scenario),
        ),
        Block::outlined(
            SURFACE_TOKEN_X,
            SURFACE_TOKEN_Y,
            SURFACE_TOKEN_WIDTH,
            SURFACE_TOKEN_HEIGHT,
            palette.surface,
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        payload_spec(palette, scenario),
        target_spec(palette, scenario),
        indicator_spec(palette),
        surface_token_spec(palette),
        mode_spec(palette, scenario),
        autoscroll_spec(palette),
        state_spec(palette, scenario),
        drop_zone_spec(palette),
    ]
}

pub(super) fn payload_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        SOURCE_X + TEXT_X_OFFSET,
        SOURCE_Y + CARD_TEXT_Y_OFFSET,
        m::FONT_8,
        palette.text,
        payload_label(scenario),
    )
}

pub(super) fn target_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        TARGET_X + TEXT_X_OFFSET,
        TARGET_Y + TARGET_TEXT_Y_OFFSET,
        m::FONT_8,
        palette.text,
        target_label(scenario),
    )
}

pub(super) fn indicator_spec(palette: &VisualPalette) -> TextSpec {
    label(
        INDICATOR_X,
        INDICATOR_Y + m::PX_8,
        m::FONT_7,
        palette.muted,
        "drop indicator",
    )
}

pub(super) fn surface_token_spec(palette: &VisualPalette) -> TextSpec {
    label(
        SURFACE_TOKEN_X + TEXT_X_OFFSET,
        SURFACE_TOKEN_Y + TOKEN_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.muted,
        "surface token",
    )
}

pub(super) fn mode_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        STATUS_X,
        STATUS_Y,
        m::FONT_7,
        palette.muted,
        mode_label(scenario),
    )
}

pub(super) fn autoscroll_spec(palette: &VisualPalette) -> TextSpec {
    label(
        STATUS_X + STATUS_GAP,
        STATUS_Y,
        m::FONT_7,
        palette.muted,
        "autoscroll=edge",
    )
}

pub(super) fn state_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        STATE_STATUS_X,
        STATUS_Y,
        m::FONT_7,
        palette.muted,
        state_label(scenario),
    )
}

pub(super) fn drop_zone_spec(palette: &VisualPalette) -> TextSpec {
    label(
        TARGET_X + TEXT_X_OFFSET,
        TARGET_Y + TARGET_TEXT_Y_OFFSET + m::PX_16,
        m::FONT_7,
        palette.muted,
        "drop zone",
    )
}

pub(super) fn label(x: usize, y: usize, size: f32, color: u32, value: &'static str) -> TextSpec {
    TextSpec::new(x, y, size, color, value)
}
