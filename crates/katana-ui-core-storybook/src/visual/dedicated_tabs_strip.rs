use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_tabs_icons::draw_pin_icon;

use super::dedicated_tabs_layout::{TabsLayoutItem, layout_items};

use super::dedicated_tabs_metrics::{
    CLOSE_ICON_X_OFFSET, CLOSE_ICON_Y_OFFSET, DIRTY_RIGHT_OFFSET, DIRTY_SIZE, DIRTY_Y_OFFSET,
    GROUP_DOT_SIZE, GROUP_DOT_X, GROUP_DOT_Y, GROUP_TEXT_X, GROUP_UNDERLINE_HEIGHT,
    PIN_ICON_X_OFFSET, PIN_ICON_Y_OFFSET, STRIP_HEIGHT, STRIP_WIDTH, STRIP_X, STRIP_Y,
    TAB_CLOSE_AREA, TAB_CLOSE_SIZE, TAB_HEIGHT, TAB_LABEL_X,
};

use super::palette::VisualPalette;

use super::screen_state_tabs::{TabsScreenState, TabsScreenTab};

use super::text::{TextBox, TextRenderer};

const TAB_ICON_SIZE: usize = 8;

const TAB_ICON_X_OFFSET: usize = 7;

const TAB_ICON_Y_OFFSET: usize = 9;

const TAB_ICON_LABEL_GAP: usize = 4;

const TAB_METADATA_MARKER_SIZE: usize = 10;

const TAB_TOOLTIP_MARKER_RIGHT_OFFSET: usize = 44;

const TAB_A11Y_MARKER_RIGHT_OFFSET: usize = 58;

const TAB_METADATA_MARKER_Y: usize = 5;

const TONE_WARNING: u32 = 0xd9904a;

#[path = "dedicated_tabs_strip/draw_tab_group.rs"]
mod draw_tab_group;
use draw_tab_group::{
    draw_group_header, draw_group_underline, draw_tab_action_icon, draw_tab_metadata_markers,
};

#[path = "dedicated_tabs_strip/draw_tab.rs"]
mod draw_tab;
pub(super) use draw_tab::draw_strip;
use draw_tab::rect_to_common;
