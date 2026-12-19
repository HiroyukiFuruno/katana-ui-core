#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceError, EguiTextSurfaceOutput, TextSurfacePaintStyle,
    TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 240.0;

const SURFACE_HEIGHT: f32 = 72.0;

const LINE_HEIGHT: f32 = 24.0;

const FONT_SIZE: f32 = 16.0;

const TEXT_COLOR: [u8; 4] = [235, 235, 235, 255];

const BACKGROUND_COLOR: [u8; 4] = [24, 24, 24, 255];

const SELECTION_COLOR: [u8; 4] = [64, 96, 160, 180];

const PREEDIT_COLOR: [u8; 4] = [255, 196, 64, 255];

const CARET_COLOR: [u8; 4] = [255, 255, 255, 255];

fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    external_focus_target: bool,
) -> Result<(egui::FullOutput, EguiTextSurfaceOutput), EguiTextSurfaceError> {
    let mut rendered = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            rendered = Some(adapter.show(ui, surface, &raster_style(), &paint_style()));
            if external_focus_target {
                let (_, response) =
                    ui.allocate_exact_size(egui::vec2(SCREEN_WIDTH, 40.0), egui::Sense::click());
                if response.clicked() {
                    response.request_focus();
                }
            }
        },
    );
    full_output.textures_delta.clear();
    Ok((
        full_output,
        rendered.ok_or(EguiTextSurfaceError::FrameNotProduced)??,
    ))
}

fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "editor".to_string(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: 400,
        },
        TEXT_COLOR,
        LINE_HEIGHT,
    )
}

fn paint_style() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: BACKGROUND_COLOR,
        gutter_background_rgba: BACKGROUND_COLOR,
        gutter_paints: Vec::new(),
        selection_rgba: SELECTION_COLOR,
        preedit_rgba: PREEDIT_COLOR,
        caret_rgba: CARET_COLOR,
        annotation_paints: Vec::new(),
    }
}

#[path = "egui_text_surface_focus_request_contract/actual_raw_input_controlled.rs"]
mod actual_raw_input_controlled;
