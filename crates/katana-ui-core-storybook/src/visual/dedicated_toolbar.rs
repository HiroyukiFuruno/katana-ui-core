use super::canvas::Canvas;
use super::dedicated_dod_common::{self as common, Block, Rect};
use super::dedicated_dod_metrics as m;
use super::dedicated_toolbar_labels;
use super::dedicated_toolbar_style::{
    accelerator_fill, action_fill, bar_fill, density_fill, more_fill, split_fill,
};
use super::layout_metrics::LayoutRect;
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;
use super::text::TextRenderer;

pub(super) const BAR_X: usize = 44;
pub(super) const BAR_Y: usize = 42;
pub(super) const BAR_WIDTH: usize = 390;
const BAR_HEIGHT: usize = 40;
pub(super) const SAVE_X: usize = 58;
pub(super) const SEARCH_X: usize = 160;
pub(super) const EXPORT_X: usize = 240;
pub(super) const MORE_X: usize = 334;
pub(super) const ACTION_Y: usize = 50;
const ACTION_WIDTH: usize = 70;
const ACTION_HEIGHT: usize = 22;
pub(super) const SPLIT_X: usize = 128;
const SPLIT_WIDTH: usize = 20;
const MORE_WIDTH: usize = 64;
pub(super) const KEYCAP_X: usize = 58;
pub(super) const KEYCAP_Y: usize = 94;
const KEYCAP_WIDTH: usize = 72;
const KEYCAP_HEIGHT: usize = 20;
pub(super) const STATUS_X: usize = 148;
pub(super) const STATUS_Y: usize = 94;
const STATUS_WIDTH: usize = 180;
const STATUS_HEIGHT: usize = 20;
pub(super) const DENSITY_X: usize = 344;
pub(super) const DENSITY_Y: usize = 94;
const DENSITY_WIDTH: usize = 76;
const DENSITY_HEIGHT: usize = 20;
pub(super) const LABEL_X_OFFSET: usize = 8;
pub(super) const LABEL_Y_OFFSET: usize = 7;
pub(super) const STATUS_TEXT_Y_OFFSET: usize = 6;
const BLOCK_COUNT: usize = 9;
pub(super) const LABEL_COUNT: usize = 8;
const SAVE_ACTION_INDEX: usize = 0;
const SPLIT_ACTION_INDEX: usize = 1;
const SEARCH_ACTION_INDEX: usize = 2;
const EXPORT_ACTION_INDEX: usize = 3;
const MORE_ACTION_INDEX: usize = 4;
const ACTION_COUNT: usize = 5;
const ACTION_BLOCK_COUNT: usize = 5;
const STATUS_BLOCK_COUNT: usize = 3;

pub(super) fn toolbar(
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

pub(super) fn action_index_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
) -> Option<usize> {
    (0..ACTION_COUNT).find(|&index| action_layout_rect(origin_x, origin_y, index).contains(x, y))
}

pub(super) fn action_rect_for_test(index: usize) -> Option<LayoutRect> {
    if index >= ACTION_COUNT {
        return None;
    }
    Some(action_layout_rect(0, 0, index))
}

fn draw_hover_border(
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

fn blocks(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> [Block; BLOCK_COUNT] {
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

fn toolbar_action_blocks(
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

fn toolbar_status_blocks(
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

fn outlined_block(x: usize, y: usize, width: usize, height: usize, fill: u32) -> Block {
    Block::outlined(x, y, width, height, fill)
}

fn action_layout_rect(origin_x: usize, origin_y: usize, index: usize) -> LayoutRect {
    let rect = action_rect(index);
    LayoutRect::new(
        origin_x + rect.x,
        origin_y + rect.y,
        rect.width,
        rect.height,
    )
}

const fn action_rect(index: usize) -> Rect {
    match index {
        SAVE_ACTION_INDEX => Rect::new(SAVE_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        SPLIT_ACTION_INDEX => Rect::new(SPLIT_X, ACTION_Y, SPLIT_WIDTH, ACTION_HEIGHT),
        SEARCH_ACTION_INDEX => Rect::new(SEARCH_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        EXPORT_ACTION_INDEX => Rect::new(EXPORT_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
        MORE_ACTION_INDEX => Rect::new(MORE_X, ACTION_Y, MORE_WIDTH, ACTION_HEIGHT),
        _ => Rect::new(SAVE_X, ACTION_Y, ACTION_WIDTH, ACTION_HEIGHT),
    }
}

#[cfg(test)]
mod tests {
    use super::{action_rect, action_rect_for_test};

    #[test]
    fn out_of_range_actions_are_rejected_or_use_safe_geometry() {
        assert_eq!(None, action_rect_for_test(usize::MAX));
        assert_eq!(action_rect(0), action_rect(usize::MAX));
    }
}
