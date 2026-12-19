use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::panel_scroll_state::PanelScrollRegion;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

#[path = "dedicated_dod_layout_scroll_area_geometry.rs"]
mod geometry;

#[path = "dedicated_dod_layout_scroll_area_status.rs"]
mod status;

pub(super) use geometry::{content_clip_rect, frame_rect, resize_handle_rect, scrollbar_drag_rect};

#[cfg(test)]
pub(super) use geometry::{status_rects, viewport_rect};

const SCROLL_PRESET_INDEX: usize = 1;

const SCROLLBAR_PRESET_INDEX: usize = 2;

const THEME_SCROLL_PRESET_INDEX: usize = 3;

pub(super) const SCROLL_AREA_FRAME_HEIGHT: usize = m::PX_156;

const VIEWPORT_X: usize = m::PX_16;

const VIEWPORT_Y: usize = m::PX_36;

const VIEWPORT_WIDTH: usize = m::PX_278;

const VIEWPORT_HEIGHT: usize = m::PX_72;

const CONTENT_X: usize = VIEWPORT_X + m::PX_8;

const CONTENT_Y: usize = VIEWPORT_Y + m::PX_10;

const CONTENT_WIDTH: usize = VIEWPORT_WIDTH - m::PX_42;

const CONTENT_HEIGHT: usize = VIEWPORT_HEIGHT - m::PX_20;

const ROW_X: usize = CONTENT_X + m::PX_6;

const ROW_Y: usize = CONTENT_Y + m::PX_4;

const ROW_WIDTH: usize = m::PX_212;

const ROW_HEIGHT: usize = m::PX_14;

const ROW_GAP: usize = m::PX_10;

const THEME_ROW_GAP: usize = m::PX_14;

const SECOND_CONTENT_ROW_INDEX: usize = 2;

const THIRD_CONTENT_ROW_INDEX: usize = 3;

const SCROLL_PRESET_OFFSET: usize = m::PX_18;

const MAX_RENDERED_OFFSET: usize = m::PX_30;

const SCROLLBAR_X: usize = m::PX_278;

const SCROLLBAR_Y: usize = m::PX_48;

const SCROLLBAR_WIDTH: usize = m::PX_8;

const SCROLLBAR_HEIGHT: usize = m::PX_52;

const LABEL_X: usize = m::PX_326;

const STATUS_Y: usize = m::PX_118;

const STATUS_WIDTH: usize = m::PX_120;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const SCROLL_CHROME_BLOCK_COUNT: usize = 4;

const SCROLL_CONTENT_BLOCK_COUNT: usize = 5;

const SCROLL_LABEL_COUNT: usize = 4;

const STATUS_LABEL_COUNT: usize = 3;

#[path = "dedicated_dod_layout_scroll_area/scroll_content_blocks.rs"]
mod scroll_content_blocks;
use scroll_content_blocks::scroll_content_blocks;

#[path = "dedicated_dod_layout_scroll_area/scroll_thumb.rs"]
mod scroll_thumb;
pub(super) use scroll_thumb::scroll_area;
use scroll_thumb::scroll_offset_for;
