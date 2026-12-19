#![cfg(feature = "egui")]

use katana_ui_core::atom::{TextArea, TextAreaEvent};

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceEvent, TextSurfaceProps, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

const VIEWPORT_WIDTH: u32 = 240;

const VIEWPORT_HEIGHT: u32 = 24;

const FONT_SIZE: f32 = 14.0;

const LINE_HEIGHT: f32 = 20.0;

const TEXT_COLOR: [u8; 4] = [240, 240, 240, 255];

fn verify_replay_direction(origin: &str, text: &str) {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut query = surface("query");
    let mut replacement = surface("replacement");
    let focused = if origin == "query" {
        &mut query
    } else {
        &mut replacement
    };
    let _ = focused.apply_action(TextSurfaceAction::SetFocus(true));
    let mut query_events = Vec::new();
    let mut replacement_events = Vec::new();
    let mut pass = 0;

    let mut output = context.run_ui(raw_input(vec![egui::Event::Text(text.into())]), |ui| {
        let query_output = adapter
            .show(ui, &mut query, &raster_style(), &paint_style())
            .expect("query surface renders");
        let replacement_output = adapter
            .show(ui, &mut replacement, &raster_style(), &paint_style())
            .expect("replacement surface renders");
        query_events.push(query_output.events);
        replacement_events.push(replacement_output.events);
        if pass == 0 {
            ui.ctx().request_discard("replay shared-adapter text input");
        }
        pass += 1;
    });
    output.textures_delta.clear();
    assert_replay_direction(
        origin,
        text,
        &query_events,
        &replacement_events,
        &query,
        &replacement,
        pass,
    );
}

fn assert_replay_direction(
    origin: &str,
    text: &str,
    query_events: &[Vec<TextSurfaceEvent>],
    replacement_events: &[Vec<TextSurfaceEvent>],
    query: &TextSurface,
    replacement: &TextSurface,
    pass: usize,
) {
    let (origin_events, foreign_events, origin_value, foreign_value) = if origin == "query" {
        (
            query_events,
            replacement_events,
            &query.state().text_area.value,
            &replacement.state().text_area.value,
        )
    } else {
        (
            replacement_events,
            query_events,
            &replacement.state().text_area.value,
            &query.state().text_area.value,
        )
    };
    assert_eq!(2, pass, "{origin}");
    assert!(origin_events[0].iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::TextInput(value)) if value == text
    )));
    assert_eq!(origin_events[0], origin_events[1], "{origin}");
    assert!(foreign_events.iter().all(Vec::is_empty), "{origin}");
    assert_eq!(text, origin_value, "{origin}");
    assert!(foreign_value.is_empty(), "{origin}");
}

fn paint_style() -> TextSurfacePaintStyle {
    TextSurfacePaintStyle {
        background_rgba: [0, 0, 0, 255],
        gutter_background_rgba: [0, 0, 0, 255],
        gutter_paints: Vec::new(),
        selection_rgba: [64, 96, 160, 255],
        preedit_rgba: [255, 192, 64, 255],
        caret_rgba: TEXT_COLOR,
        annotation_paints: Vec::new(),
    }
}

#[path = "egui_text_surface_replay_contract/input_raw_replays.rs"]
mod input_raw_replays;
use input_raw_replays::{raster_style, raw_input, surface};
