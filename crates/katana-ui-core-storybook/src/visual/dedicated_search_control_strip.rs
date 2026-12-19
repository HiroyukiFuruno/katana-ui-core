use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::dedicated_search_control_strip_style::{
    count_fill, navigation_fill, option_fill, query_fill, query_label, replace_fill, replace_label,
    result_label, status_label,
};

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

#[path = "dedicated_search_control_strip_label_contract.rs"]
mod label_contract;

pub(super) const SEARCH_CONTROL_X: usize = 30;

pub(super) const SEARCH_CONTROL_Y: usize = 34;

const STRIP_WIDTH: usize = 300;

const STRIP_HEIGHT: usize = 86;

const QUERY_X: usize = 42;

const QUERY_Y: usize = 54;

const QUERY_WIDTH: usize = 120;

const FIELD_HEIGHT: usize = 22;

const COUNT_X: usize = 170;

const COUNT_WIDTH: usize = 42;

const NAV_X: usize = 220;

const NAV_WIDTH: usize = 26;

const NAV_GAP: usize = 30;

const OPTION_X: usize = 42;

const OPTION_Y: usize = 88;

const OPTION_WIDTH: usize = 42;

const OPTION_GAP: usize = 48;

const REPLACE_X: usize = 194;

const REPLACE_WIDTH: usize = 92;

const STATUS_X: usize = 338;

const STATUS_Y: usize = 92;

const STATUS_WIDTH: usize = 140;

const STATUS_HEIGHT: usize = 20;

const SURFACE_TOKEN_X: usize = 338;

const SURFACE_TOKEN_Y: usize = 34;

const SURFACE_TOKEN_WIDTH: usize = 140;

const SURFACE_TOKEN_HEIGHT: usize = 18;

const TEXT_X_OFFSET: usize = 8;

const TEXT_Y_OFFSET: usize = 6;

const TOKEN_TEXT_Y_OFFSET: usize = 5;

const INPUT_BLOCK_COUNT: usize = 3;

const CONTROL_BLOCK_COUNT: usize = 6;

const CONTRACT_BLOCK_COUNT: usize = 3;

const INPUT_LABEL_COUNT: usize = 2;

const CONTROL_LABEL_COUNT: usize = 6;

const CONTRACT_LABEL_COUNT: usize = 2;

#[path = "dedicated_search_control_strip/label_block_spec.rs"]
mod label_block_spec;
use label_block_spec::{
    nav_block, nav_label, option_block, option_label, query_caret, query_label_spec,
    replace_label_spec, result_label_spec, status_block,
};

#[path = "dedicated_search_control_strip/blocks_labels_block.rs"]
mod blocks_labels_block;
pub(super) use blocks_labels_block::search_control_strip;
