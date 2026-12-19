#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceOutput, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceGutter, TextSurfaceLogicalPixels,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceScrollAlignment,
    TextSurfaceScrollRequest, TextSurfaceScrollRequestRejection, TextSurfaceScrollRequestToken,
    TextSurfaceScrollTarget, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const VIEWPORT_HEIGHT: f32 = 32.0;

const FONT_SIZE: f32 = 16.0;

const LINE_HEIGHT: f32 = 24.0;

const FONT_WEIGHT: u16 = 400;

const TEXT_COLOR: [u8; 4] = [235, 235, 235, 255];

const BACKGROUND_COLOR: [u8; 4] = [24, 24, 24, 255];

const GUTTER_COLOR: [u8; 4] = [32, 32, 32, 255];

const SELECTION_COLOR: [u8; 4] = [64, 96, 160, 180];

const PREEDIT_COLOR: [u8; 4] = [255, 196, 64, 255];

const CARET_COLOR: [u8; 4] = [255, 255, 255, 255];

#[path = "egui_text_surface_scroll_precision_contract/assert_style.rs"]
mod assert_style;
use assert_style::{
    assert_accesskit_text_input, assert_acknowledgement, center, is_scroll_request_event,
    pointer_button, run_frame, source,
};

#[path = "egui_text_surface_scroll_precision_contract/relative.rs"]
mod relative;
