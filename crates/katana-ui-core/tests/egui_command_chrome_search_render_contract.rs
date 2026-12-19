#![cfg(feature = "egui")]

use katana_ui_core::egui::command_chrome::{
    CommandChromePaintOperationKind, CommandChromePaintStyle, CommandChromeRasterStyle,
    EguiCommandChromeAdapter, EguiCommandChromeDrawLayer, EguiCommandChromeSearchOutput,
    EguiCommandChromeSearchStyle,
};

use katana_ui_core::egui::text_surface::{TextSurfacePaintStyle, TextSurfaceRasterStyle};

use katana_ui_core::molecule::RgbaColor;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeCapability, CommandChromeDisplayMode,
    CommandChromeSearchEvent, CommandChromeSearchPresentation, CommandChromeSearchStrip,
    CommandChromeText, CommandChromeToolbar, SearchControlCapabilities, SearchControlIconSlot,
    SearchControlIcons, SearchControlStrings, SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::structured::{
    ReplaceMode, SearchControlStrip, SearchControlStripEvent, SearchNavigationDirection,
    SearchOptionKind, SearchReplaceScope,
};

use katana_ui_core::render_model::UiIconProps;

use katana_ui_core::svg_raster::UiSvgRasterConfig;

use katana_ui_core::text_raster::PlatformTextRasterConfig;

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 1440.0;

const SCREEN_HEIGHT: f32 = 320.0;

#[path = "egui_command_chrome_search_render_contract/search_style.rs"]
mod search_style;
use search_style::{
    assert_navigation, control_point, key_event, plan_has_fill, query_changes,
    run_frame_preserving_textures, search_style,
};

#[path = "egui_command_chrome_search_render_contract/controlled_search_presentation_preserves.rs"]
mod controlled_search_presentation_preserves;
use controlled_search_presentation_preserves::run_frame;

#[path = "egui_command_chrome_search_render_contract/toolbar_style.rs"]
mod toolbar_style;
use toolbar_style::{expect_output, paint_style, pointer_button, raster_style};

#[path = "egui_command_chrome_search_render_contract/search_closed_control.rs"]
mod search_closed_control;
use search_closed_control::{center, strings, strip};

#[path = "egui_command_chrome_search_render_contract/search_artifact_plan_owns.rs"]
mod search_artifact_plan_owns;

#[path = "egui_command_chrome_search_render_contract/actual_egui_search_strip.rs"]
mod actual_egui_search_strip;
