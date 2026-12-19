#![cfg(feature = "egui")]
use katana_ui_core::atom::{
    TextArea, TextAreaAction, TextAreaCompositionPhase, TextAreaEvent, TextAreaSelection,
};
use katana_ui_core::component::ComponentAction;
use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceDrawLayer, EguiTextSurfaceError,
    EguiTextSurfaceInputPolicy, EguiTextSurfaceKey, EguiTextSurfaceOutput, TextSurfaceGutterPaint,
    TextSurfacePaintOperationKind, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};
use katana_ui_core::interaction::UiAction;
use katana_ui_core::render_model::{UiIconProps, UiTextSpan};
use katana_ui_core::text_raster::{PlatformTextRasterConfig, PlatformTextRasterError};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAccessibilityTarget, TextSurfaceAction,
    TextSurfaceAutomaticGutterPresentation, TextSurfaceAutomaticGutterRangeOverride,
    TextSurfaceClipboardOperation, TextSurfaceEvent, TextSurfaceGutter,
    TextSurfaceGutterRangeStartAnchor, TextSurfaceGutterRow, TextSurfaceHistoryOperation,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceScrollAlignment,
    TextSurfaceScrollRequest, TextSurfaceScrollRequestRejection, TextSurfaceScrollRequestToken,
    TextSurfaceScrollTarget, TextSurfaceViewport,
};
use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;
const SCREEN_HEIGHT: f32 = 360.0;
const SCROLL_SCREEN_HEIGHT: f32 = 64.0;
const GUTTER_WIDTH: u32 = 32;
const FONT_SIZE: f32 = 16.0;
const LINE_HEIGHT: f32 = 24.0;
const FONT_WEIGHT: u16 = 400;
const TEXT_COLOR: [u8; 4] = [235, 235, 235, 255];
const BACKGROUND_COLOR: [u8; 4] = [24, 24, 24, 255];
const GUTTER_COLOR: [u8; 4] = [32, 32, 32, 255];
const ACTIVE_GUTTER_BACKGROUND: [u8; 4] = [90, 130, 190, 220];
const HOVERED_GUTTER_BACKGROUND: [u8; 4] = [70, 110, 170, 220];
const SELECTION_COLOR: [u8; 4] = [64, 96, 160, 180];
const PREEDIT_COLOR: [u8; 4] = [255, 196, 64, 255];
const CARET_COLOR: [u8; 4] = [255, 255, 255, 255];
const TEXT_START_X: f32 = 40.0;
const TEXT_Y: f32 = 8.0;
const SCROLL_DELTA_Y: f32 = 24.0;

#[path = "egui_text_surface_interaction_contract/frame.rs"]
mod frame;
use frame::*;

#[path = "egui_text_surface_interaction_contract/output.rs"]
mod output;
use output::*;

#[path = "egui_text_surface_interaction_contract/events.rs"]
mod events;
use events::*;

#[path = "egui_text_surface_interaction_contract/clipboard_history.rs"]
mod clipboard_history;

#[path = "egui_text_surface_interaction_contract/command_keys.rs"]
mod command_keys;

#[path = "egui_text_surface_interaction_contract/wheel.rs"]
mod wheel;

#[path = "egui_text_surface_interaction_contract/preedit_viewport.rs"]
mod preedit_viewport;

#[path = "egui_text_surface_interaction_contract/viewport_accessibility.rs"]
mod viewport_accessibility;

#[path = "egui_text_surface_interaction_contract/pointer_commit.rs"]
mod pointer_commit;

#[path = "egui_text_surface_interaction_contract/controlled_focus.rs"]
mod controlled_focus;

#[path = "egui_text_surface_interaction_contract/gutter_layout.rs"]
mod gutter_layout;

#[path = "egui_text_surface_interaction_contract/gutter_digits.rs"]
mod gutter_digits;

#[path = "egui_text_surface_interaction_contract/marker_bounds.rs"]
mod marker_bounds;

#[path = "egui_text_surface_interaction_contract/rejected_scroll.rs"]
mod rejected_scroll;

#[path = "egui_text_surface_interaction_contract/context_menu.rs"]
mod context_menu;

#[path = "egui_text_surface_interaction_contract/legacy_marker.rs"]
mod legacy_marker;

#[path = "egui_text_surface_interaction_contract/raster_failure.rs"]
mod raster_failure;

#[path = "egui_text_surface_interaction_contract/activate_marker.rs"]
mod activate_marker;

#[path = "egui_text_surface_interaction_contract/replace_marker_source.rs"]
mod replace_marker_source;

#[path = "egui_text_surface_interaction_contract/gutter_activation.rs"]
mod gutter_activation;

#[path = "egui_text_surface_interaction_contract/scroll_bytes_and_relative.rs"]
mod scroll_bytes_and_relative;

#[path = "egui_text_surface_interaction_contract/controlled_scroll.rs"]
mod controlled_scroll;

#[path = "egui_text_surface_interaction_contract/composition_ranges.rs"]
mod composition_ranges;

fn surface() -> TextSurface {
    let text = "日本語 ⭐️";
    TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("editor").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(TextSurfaceGutterRow::new(0, "1").accessibility_label("1 行目")),
        ),
    )
}

fn center_bounds(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "editor".to_string(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
        },
        TEXT_COLOR,
        LINE_HEIGHT,
    )
}

fn paint_style() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: BACKGROUND_COLOR,
        gutter_background_rgba: GUTTER_COLOR,
        gutter_paints: Vec::new(),
        selection_rgba: SELECTION_COLOR,
        preedit_rgba: PREEDIT_COLOR,
        caret_rgba: CARET_COLOR,
        annotation_paints: Vec::new(),
    }
}
