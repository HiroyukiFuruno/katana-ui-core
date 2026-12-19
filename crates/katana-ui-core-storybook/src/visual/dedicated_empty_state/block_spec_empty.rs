use super::{
    ACTION_HEIGHT, ACTION_TEXT_Y_OFFSET, ALIGNMENT_MARKER_HEIGHT, ALIGNMENT_MARKER_WIDTH,
    ALIGNMENT_MARKER_Y, BLOCK_COUNT, BODY_X, BODY_Y, Block, Canvas, EMPTY_STATE_HEIGHT,
    EMPTY_STATE_WIDTH, EMPTY_STATE_X, EMPTY_STATE_Y, HEADING_X, HEADING_Y, ILLUSTRATION_SIZE,
    ILLUSTRATION_X, ILLUSTRATION_Y, LABEL_COUNT, PRIMARY_WIDTH, PRIMARY_X, PRIMARY_Y, Rect,
    SECONDARY_WIDTH, SECONDARY_X, SECONDARY_Y, STATUS_HEIGHT, STATUS_WIDTH, STATUS_X, STATUS_Y,
    SURFACE_TOKEN_HEIGHT, SURFACE_TOKEN_WIDTH, SURFACE_TOKEN_X, SURFACE_TOKEN_Y, ScenarioContext,
    TEXT_X_OFFSET, TextRenderer, TextSpec, VisualPalette, alignment_marker_x, body_label, common,
    contract_spec, heading_label, illustration_fill, m, panel_fill, primary_fill,
    secondary_action_spec, secondary_fill, status_spec, surface_token_spec,
};

pub(in super::super) fn empty_state(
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
        "Empty state",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        empty_state_frame(palette, scenario),
        illustration_block(palette, scenario),
        alignment_marker(palette, scenario),
        action_block(
            PRIMARY_X,
            PRIMARY_Y,
            PRIMARY_WIDTH,
            primary_fill(palette, scenario),
        ),
        action_block(
            SECONDARY_X,
            SECONDARY_Y,
            SECONDARY_WIDTH,
            secondary_fill(palette, scenario),
        ),
        surface_token_block(palette),
        status_block(palette),
        illustration_cutout(palette),
    ]
}

pub(super) fn empty_state_frame(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        EMPTY_STATE_X,
        EMPTY_STATE_Y,
        EMPTY_STATE_WIDTH,
        EMPTY_STATE_HEIGHT,
        panel_fill(palette, scenario),
    )
}

pub(super) fn illustration_block(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::outlined(
        ILLUSTRATION_X,
        ILLUSTRATION_Y,
        ILLUSTRATION_SIZE,
        ILLUSTRATION_SIZE,
        illustration_fill(palette, scenario),
    )
}

pub(super) fn alignment_marker(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Block {
    Block::new(
        alignment_marker_x(scenario),
        ALIGNMENT_MARKER_Y,
        ALIGNMENT_MARKER_WIDTH,
        ALIGNMENT_MARKER_HEIGHT,
        illustration_fill(palette, scenario),
    )
}

pub(super) fn action_block(x: usize, y: usize, width: usize, fill: u32) -> Block {
    Block::outlined(x, y, width, ACTION_HEIGHT, fill)
}

pub(super) fn surface_token_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        SURFACE_TOKEN_X,
        SURFACE_TOKEN_Y,
        SURFACE_TOKEN_WIDTH,
        SURFACE_TOKEN_HEIGHT,
        palette.surface,
    )
}

pub(super) fn status_block(palette: &VisualPalette) -> Block {
    Block::outlined(
        STATUS_X,
        STATUS_Y,
        STATUS_WIDTH,
        STATUS_HEIGHT,
        palette.panel,
    )
}

pub(super) fn illustration_cutout(palette: &VisualPalette) -> Block {
    Block::new(
        ILLUSTRATION_X + m::PX_8,
        ILLUSTRATION_Y + m::PX_8,
        m::PX_12,
        m::PX_12,
        palette.background,
    )
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        heading_spec(palette, scenario),
        body_spec(palette, scenario),
        primary_action_spec(palette),
        secondary_action_spec(palette),
        surface_token_spec(palette),
        status_spec(palette, scenario),
        contract_spec(palette),
    ]
}

pub(super) fn heading_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        HEADING_X,
        HEADING_Y,
        m::FONT_10,
        palette.text,
        heading_label(scenario),
    )
}

pub(super) fn body_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    TextSpec::new(
        BODY_X,
        BODY_Y,
        m::FONT_8,
        palette.muted,
        body_label(scenario),
    )
}

pub(super) fn primary_action_spec(palette: &VisualPalette) -> TextSpec {
    TextSpec::new(
        PRIMARY_X + TEXT_X_OFFSET,
        PRIMARY_Y + ACTION_TEXT_Y_OFFSET,
        m::FONT_7,
        palette.text,
        "reload",
    )
}
