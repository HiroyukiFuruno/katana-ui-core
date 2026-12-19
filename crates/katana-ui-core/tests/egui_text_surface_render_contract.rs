#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceDrawLayer, EguiTextSurfaceError, TextSurfaceGutterPaint,
    TextSurfacePaintOperationKind, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::{UiIconProps, UiTextSpan};

use katana_ui_core::text_raster::{PlatformTextRasterConfig, PlatformTextRasterError};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAccessibilityActionKind, TextSurfaceAccessibilityLabels,
    TextSurfaceAccessibilityTarget, TextSurfaceAction, TextSurfaceAnnotation,
    TextSurfaceAnnotationStyle, TextSurfaceAutomaticGutterPresentation,
    TextSurfaceAutomaticGutterRangeOverride, TextSurfaceClipboardOperation, TextSurfaceEvent,
    TextSurfaceGutter, TextSurfaceGutterRangeStartAnchor, TextSurfaceGutterRow,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 360.0;

const GUTTER_WIDTH: u32 = 32;

const FONT_SIZE: f32 = 16.0;

const LINE_HEIGHT: f32 = 24.0;

const FONT_WEIGHT: u16 = 400;

const TEXT_COLOR: [u8; 4] = [235, 235, 235, 255];

const BACKGROUND_COLOR: [u8; 4] = [24, 24, 24, 255];

const GUTTER_COLOR: [u8; 4] = [32, 32, 32, 255];

const SELECTION_COLOR: [u8; 4] = [64, 96, 160, 180];

const PREEDIT_COLOR: [u8; 4] = [255, 196, 64, 255];

const CARET_COLOR: [u8; 4] = [255, 255, 255, 255];

const GUTTER_CLICK_X: f32 = 16.0;

const SURFACE_CLICK_Y: f32 = 8.0;

#[path = "egui_text_surface_render_contract/actual_egui_gutter_and.rs"]
mod actual_egui_gutter_and;

#[path = "egui_text_surface_render_contract/soft_wrapped_public_surface.rs"]
mod soft_wrapped_public_surface;

#[path = "egui_text_surface_render_contract/actual_accesskit_tree_exposes.rs"]
mod actual_accesskit_tree_exposes;

#[path = "egui_text_surface_render_contract/actual_egui_text_ime.rs"]
mod actual_egui_text_ime;
use actual_egui_text_ime::pointer_button;

#[path = "egui_text_surface_render_contract/actual_egui_scroll_uses.rs"]
mod actual_egui_scroll_uses;

#[path = "egui_text_surface_render_contract/accesskit_exposes.rs"]
mod accesskit_exposes;

#[path = "egui_text_surface_render_contract/paint_run_style.rs"]
mod paint_run_style;
use paint_run_style::{paint_style, raster_style, run_frame};

#[path = "egui_text_surface_render_contract/surface_paint_closed.rs"]
mod surface_paint_closed;
use surface_paint_closed::{readonly_surface, surface};

#[path = "egui_text_surface_render_contract/actual.rs"]
mod actual;
