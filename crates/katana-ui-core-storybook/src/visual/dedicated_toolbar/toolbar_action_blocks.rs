use super::{
    ACTION_BLOCK_COUNT, ACTION_COUNT, ACTION_HEIGHT, ACTION_WIDTH, ACTION_Y, BAR_HEIGHT, BAR_WIDTH,
    BAR_X, BAR_Y, BLOCK_COUNT, Block, Canvas, DENSITY_HEIGHT, DENSITY_WIDTH, DENSITY_X, DENSITY_Y,
    EXPORT_ACTION_INDEX, EXPORT_X, KEYCAP_HEIGHT, KEYCAP_WIDTH, KEYCAP_X, KEYCAP_Y, LayoutRect,
    MORE_ACTION_INDEX, MORE_WIDTH, MORE_X, Rect, SAVE_ACTION_INDEX, SAVE_X, SEARCH_ACTION_INDEX,
    SEARCH_X, SPLIT_ACTION_INDEX, SPLIT_WIDTH, SPLIT_X, STATUS_BLOCK_COUNT, STATUS_HEIGHT,
    STATUS_WIDTH, STATUS_X, STATUS_Y, ScenarioContext, TextRenderer, VisualPalette,
    accelerator_fill, action_fill, action_layout_rect, bar_fill, common, dedicated_toolbar_labels,
    density_fill, m, more_fill, split_fill,
};

pub(in super::super) fn toolbar(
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
        "Toolbar",
        &blocks(palette, scenario),
        &dedicated_toolbar_labels::labels(palette, scenario),
    );
    draw_hover_border(canvas, palette, scenario, x, y);
}

pub(in super::super) fn action_rect_for_test(index: usize) -> Option<LayoutRect> {
    if index >= ACTION_COUNT {
        return None;
    }
    Some(action_layout_rect(0, 0, index))
}

pub(super) fn draw_hover_border(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let Some(index) = scenario.screen_state.hovered_toolbar_action_index else {
        return;
    };
    let rect = action_rect(index).at(x, y);
    canvas.stroke_rect(
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        palette.hover_border,
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    let [save, split, search, export, more] = toolbar_action_blocks(palette, scenario);
    let [keycap, status, density] = toolbar_status_blocks(palette, scenario);
    [
        outlined_block(
            BAR_X,
            BAR_Y,
            BAR_WIDTH,
            BAR_HEIGHT,
            bar_fill(palette, scenario),
        ),
        save,
        split,
        search,
        export,
        more,
        keycap,
        status,
        density,
    ]
}

pub(super) fn toolbar_action_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; ACTION_BLOCK_COUNT] {
    [
        outlined_block(
            SAVE_X,
            ACTION_Y,
            ACTION_WIDTH,
            ACTION_HEIGHT,
            action_fill(palette, scenario),
        ),
        outlined_block(
            SPLIT_X,
            ACTION_Y,
            SPLIT_WIDTH,
            ACTION_HEIGHT,
            split_fill(palette, scenario),
        ),
        outlined_block(
            SEARCH_X,
            ACTION_Y,
            ACTION_WIDTH,
            ACTION_HEIGHT,
            action_fill(palette, scenario),
        ),
        outlined_block(
            EXPORT_X,
            ACTION_Y,
            ACTION_WIDTH,
            ACTION_HEIGHT,
            action_fill(palette, scenario),
        ),
        outlined_block(
            MORE_X,
            ACTION_Y,
            MORE_WIDTH,
            ACTION_HEIGHT,
            more_fill(palette, scenario),
        ),
    ]
}

pub(super) fn toolbar_status_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; STATUS_BLOCK_COUNT] {
    [
        outlined_block(
            KEYCAP_X,
            KEYCAP_Y,
            KEYCAP_WIDTH,
            KEYCAP_HEIGHT,
            accelerator_fill(palette, scenario),
        ),
        outlined_block(
            STATUS_X,
            STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        ),
        outlined_block(
            DENSITY_X,
            DENSITY_Y,
            DENSITY_WIDTH,
            DENSITY_HEIGHT,
            density_fill(palette, scenario),
        ),
    ]
}

pub(super) fn outlined_block(x: usize, y: usize, width: usize, height: usize, fill: u32) -> Block {
    Block::outlined(x, y, width, height, fill)
}

pub(super) const fn action_rect(index: usize) -> Rect {
    match index {
        SAVE_ACTION_INDEX => Rect::new(SAVE_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        SPLIT_ACTION_INDEX => Rect::new(SPLIT_X, ACTION_Y, SPLIT_WIDTH, ACTION_HEIGHT),
        SEARCH_ACTION_INDEX => Rect::new(SEARCH_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        EXPORT_ACTION_INDEX => Rect::new(EXPORT_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        MORE_ACTION_INDEX => Rect::new(MORE_X, ACTION_Y, MORE_WIDTH, ACTION_HEIGHT),
        _ => Rect::new(SAVE_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
    }
}
