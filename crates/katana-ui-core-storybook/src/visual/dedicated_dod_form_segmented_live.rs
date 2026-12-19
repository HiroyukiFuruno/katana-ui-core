use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::{TextRenderer, TextVerticalBox};

const DISABLED: u32 = 0x2d2d30;

const SEGMENT_X: usize = 18;

const SEGMENT_Y: usize = 44;

const SEGMENT_WIDTH: usize = 92;

const SEGMENT_HEIGHT: usize = 28;

const SEGMENT_COUNT: usize = 3;

const DEFAULT_SEGMENT_INDEX: usize = 0;

const SELECTED_SEGMENT_INDEX: usize = 1;

const DISABLED_SEGMENT_INDEX: usize = SEGMENT_COUNT - 1;

const SEGMENT_MARKER_HEIGHT: usize = 3;

const STATUS_X: usize = 204;

const STATUS_Y: usize = 36;

const STATUS_WIDTH: usize = 120;

const STATUS_HEIGHT: usize = 20;

const STATUS_GAP: usize = 8;

const TEXT_X: usize = 10;

const TEXT_Y: usize = 6;

#[derive(Clone, Copy)]
struct SegmentRender<'a> {
    label: &'a str,
    index: usize,
    selected: usize,
    disabled: bool,
    themed: bool,
    origin_x: usize,
    origin_y: usize,
}

fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let rows = [
        status_action(scenario),
        status_event(scenario),
        status_state(scenario),
    ];
    for (index, row) in rows.into_iter().enumerate() {
        let row_y = y + STATUS_Y + index * (STATUS_HEIGHT + STATUS_GAP);
        canvas.fill_rect(
            x + STATUS_X,
            row_y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        );
        canvas.stroke_rect(
            x + STATUS_X,
            row_y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.border,
        );
        text.draw(
            canvas,
            row,
            x + STATUS_X + TEXT_X,
            row_y + TEXT_Y,
            m::FONT_8,
            palette.muted,
        );
    }
}

#[path = "dedicated_dod_form_segmented_live/segment_status_draw.rs"]
mod segment_status_draw;
pub(super) use segment_status_draw::segmented;
use segment_status_draw::{status_action, status_event, status_state};
