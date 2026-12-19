use katana_ui_core::egui::command_chrome::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeSearchStyle,
};

use katana_ui_core::egui::text_surface::{TextSurfacePaintStyle, TextSurfaceRasterStyle};

use katana_ui_core::interaction::placement::Rect;

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeCapability, CommandChromeDropdown, CommandChromeDropdownItem,
    CommandChromeDropdownTrigger, CommandChromeSearchPresentation, CommandChromeSearchStrip,
    CommandChromeText, CommandChromeToolbar, CommandChromeToolbarPresentation,
    FloatingCommandToolbar, SearchControlCapabilities, SearchControlStrings,
    SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::structured::{ReplaceMode, SearchControlStrip, SearchOptions};

use katana_ui_core::render_model::UiNodeId;

use katana_ui_core::theme::{FontFamily, FontToken};

pub(super) const FRAME_WIDTH: f32 = 1280.0;

pub(super) const FRAME_HEIGHT: f32 = 720.0;

const CODE_DROPDOWN_ITEM_COUNT: usize = 17;

const FLOATING_ANCHOR_X: i32 = 400;

const FLOATING_ANCHOR_Y: i32 = 260;

const FLOATING_ANCHOR_WIDTH: u32 = 80;

const FLOATING_ANCHOR_HEIGHT: u32 = 24;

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

const SELECTION_RGBA: [u8; 4] = [63, 91, 135, 255];

const PREEDIT_RGBA: [u8; 4] = [255, 196, 64, 255];

const CARET_RGBA: [u8; 4] = [255, 255, 255, 255];

const ACTIVE_CONTROL_RGBA: [u8; 4] = [58, 86, 128, 255];

pub(super) fn search_presentation() -> CommandChromeSearchPresentation {
    CommandChromeSearchPresentation {
        query: "日本語 ⭐️".to_string(),
        options: SearchOptions::default(),
        result_count: Some(SEARCH_RESULT_COUNT),
        active_index: Some(SEARCH_ACTIVE_RESULT),
        replace_mode: ReplaceMode::Visible,
        replace_value: "置換後 ⭐️".to_string(),
        strings: strings(),
        capabilities: SearchControlCapabilities::all_available(),
        icons: Default::default(),
    }
}

pub(super) fn raster_style() -> CommandChromeRasterStyle {
    let [red, green, blue, alpha] = TEXT_RGBA;
    CommandChromeRasterStyle {
        font: FontToken {
            name: "storybook-command-chrome".to_string(),
            family: FontFamily::Proportional,
            size: FONT_SIZE_PX,
            weight: FONT_WEIGHT_NORMAL,
        },
        text_color_rgba: TEXT_RGBA,
        icon_color: katana_ui_core::molecule::RgbaColor::new(red, green, blue, alpha),
        line_height_px: TEXT_LINE_HEIGHT_PX,
        icon_size_px: ICON_SIZE_PX,
    }
}

pub(super) fn search_style() -> EguiCommandChromeSearchStyle {
    let input_raster =
        TextSurfaceRasterStyle::new(raster_style().font, TEXT_RGBA, TEXT_LINE_HEIGHT_PX);
    EguiCommandChromeSearchStyle {
        input_raster,
        input_paint: TextSurfacePaintStyle {
            background_rgba: INPUT_BACKGROUND_RGBA,
            gutter_background_rgba: INPUT_BACKGROUND_RGBA,
            gutter_paints: Vec::new(),
            selection_rgba: SELECTION_RGBA,
            preedit_rgba: PREEDIT_RGBA,
            caret_rgba: CARET_RGBA,
            annotation_paints: Vec::new(),
        },
        input_width_px: INPUT_WIDTH_PX,
        input_height_px: INPUT_HEIGHT_PX,
        gap_px: INPUT_GAP_PX,
        control_padding_px: CONTROL_PADDING_PX,
        active_control_rgba: ACTIVE_CONTROL_RGBA,
    }
}

#[path = "command_chrome_fixture/fixture_toolbar_floating.rs"]
mod fixture_toolbar_floating;
use fixture_toolbar_floating::strings;
pub(super) use fixture_toolbar_floating::{
    floating_fixture, floating_toolbar_presentation, paint_style, search_fixture, toolbar_fixture,
    toolbar_presentation,
};

#[cfg(test)]
pub(super) use fixture_toolbar_floating::floating_toolbar_fixture;
