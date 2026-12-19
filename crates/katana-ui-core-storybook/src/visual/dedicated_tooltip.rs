use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::preview_detail;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PAGE: &str = "tooltip";

const BUBBLE_X: usize = 112;

const BUBBLE_EDGE_X: usize = 264;

const BUBBLE_Y: usize = 34;

const BUBBLE_WIDTH: usize = 132;

const BUBBLE_HEIGHT: usize = 26;

const ANCHOR_X: usize = 134;

const ANCHOR_Y: usize = 72;

const ANCHOR_WIDTH: usize = 80;

const ANCHOR_HEIGHT: usize = 22;

const EDGE_ANCHOR_X: usize = 314;

const STATUS_X: usize = 26;

const STATUS_Y: usize = 100;

const STATUS_WIDTH: usize = 92;

const STATUS_HEIGHT: usize = 18;

const STATUS_GAP: usize = 8;

const LABEL_X_OFFSET: usize = 8;

const LABEL_Y_OFFSET: usize = 7;

const STATUS_TEXT_X: usize = 7;

const STATUS_TEXT_Y: usize = 5;

const POINTER_Y_OFFSET: usize = 6;

const POINTER_WIDTH: usize = 10;

const POINTER_HEIGHT: usize = 6;

const BLOCK_COUNT: usize = 5;

const LABEL_COUNT: usize = 5;

const ANCHOR_PRESET_INDEX: usize = 0;

const HOVER_PRESET_INDEX: usize = 1;

const EDGE_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

#[path = "dedicated_tooltip/label_anchor_pointer.rs"]
mod label_anchor_pointer;
pub(super) use label_anchor_pointer::anchor_hit_rect;
use label_anchor_pointer::{
    action_label, anchor_fill, anchor_text, bubble_label, bubble_text, event_label, pointer_fill,
    pointer_height, pointer_width, state_label,
};

#[path = "dedicated_tooltip/bubble_x.rs"]
mod bubble_x;
pub(super) use bubble_x::tooltip;
use bubble_x::{bubble_fill, bubble_visible, is_open};
