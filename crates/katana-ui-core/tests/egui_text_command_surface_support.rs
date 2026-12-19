#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeSearchStyle,
};

use katana_ui_core::egui::text_surface::{
    TextSurfaceAnnotationPaint, TextSurfaceGutterPaint, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

use katana_ui_core::interaction::placement::{Rect, Size};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeCapability, CommandChromeDropdown, CommandChromeDropdownItem,
    CommandChromeDropdownTrigger, CommandChromeSearchStrip, CommandChromeText,
    CommandChromeToolbar, FloatingCommandToolbar, FloatingCommandToolbarLayout,
    SearchControlCapabilities, SearchControlStrings, SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::structured::{ReplaceMode, SearchControlStrip, SearchOptions};

use katana_ui_core::render_model::{UiNodeId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAnnotation, TextSurfaceAnnotationStyle, TextSurfaceGutter,
    TextSurfaceGutterRow, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

pub const FRAME_WIDTH: f32 = 1280.0;

pub const FRAME_HEIGHT: f32 = 720.0;

const CODE_DROPDOWN_ITEM_COUNT: usize = 17;

const FLOATING_ANCHOR_X: i32 = 400;

const FLOATING_ANCHOR_Y: i32 = 260;

const FLOATING_ANCHOR_WIDTH: u32 = 80;

const FLOATING_ANCHOR_HEIGHT: u32 = 24;

const FLOATING_PANEL_WIDTH: u32 = 260;

const FLOATING_PANEL_HEIGHT: u32 = 44;

const SEARCH_RESULT_COUNT: usize = 3;

const SEARCH_ACTIVE_RESULT: usize = 1;

const FONT_SIZE_PX: f32 = 15.0;

const FONT_WEIGHT_NORMAL: u16 = 400;

const TEXT_LINE_HEIGHT_PX: f32 = 22.0;

const ICON_SIZE_PX: u32 = 16;

const INPUT_WIDTH_PX: u32 = 190;

const INPUT_HEIGHT_PX: u32 = 30;

const INPUT_GAP_PX: u32 = 6;

const CONTROL_PADDING_PX: u32 = 6;

const TEXT_RGBA: [u8; 4] = [235, 235, 235, 255];

const ACTION_RGBA: [u8; 4] = [36, 36, 38, 255];

const HOVERED_ACTION_RGBA: [u8; 4] = [62, 82, 108, 255];

const DISABLED_ACTION_RGBA: [u8; 4] = [48, 48, 50, 255];

const INPUT_BACKGROUND_RGBA: [u8; 4] = [28, 28, 30, 255];

const PREEDIT_RGBA: [u8; 4] = [255, 196, 64, 255];

const CARET_RGBA: [u8; 4] = [255, 255, 255, 255];

const ACTIVE_CONTROL_RGBA: [u8; 4] = [58, 86, 128, 255];

const SURFACE_WIDTH: f32 = 960.0;

const SURFACE_HEIGHT: f32 = 288.0;

const GUTTER_WIDTH: u32 = 40;

const SURFACE_FONT_SIZE: f32 = 16.0;

const SURFACE_LINE_HEIGHT_PX: f32 = 24.0;

const SURFACE_FONT_WEIGHT: u16 = 400;

const TEXT_COLOR: [u8; 4] = [235, 235, 235, 255];

const BACKGROUND_COLOR: [u8; 4] = [24, 24, 24, 255];

const GUTTER_COLOR: [u8; 4] = [32, 32, 32, 255];

const SELECTION_COLOR: [u8; 4] = [64, 96, 160, 180];

const PREEDIT_COLOR: [u8; 4] = [255, 196, 64, 255];

const CARET_COLOR: [u8; 4] = [255, 255, 255, 255];

const ACTIVE_GUTTER_BACKGROUND: [u8; 4] = [48, 64, 88, 255];

const MARKED_GUTTER_BACKGROUND: [u8; 4] = [72, 56, 40, 255];

const ANNOTATION_COLOR: [u8; 4] = [255, 196, 64, 255];

const FIRST_DISPLAY_LINE: usize = 1;

const STORY_LINE_COUNT: usize = 13;

const ANNOTATION_START: usize = 8;

const ANNOTATION_END: usize = 11;

#[path = "egui_text_command_surface_support/fixture_search.rs"]
mod fixture_search;
pub use fixture_search::{script_line_height, search_fixture, search_style, text_surface_fixture};

#[path = "egui_text_command_surface_support/style_text_raster.rs"]
mod style_text_raster;
pub use style_text_raster::{
    floating_fixture, paint_style, paint_style_text, raster_style, raster_style_text, text_paint,
    text_raster, toolbar_fixture,
};
