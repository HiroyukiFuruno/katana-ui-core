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

#[test]
fn discarded_public_raw_input_replays_to_its_origin_surface_only() {
    for (origin, text) in [
        ("query", "query needle"),
        ("replacement", "replacement needle"),
    ] {
        verify_replay_direction(origin, text);
    }
}

#[test]
fn late_discard_replays_text_and_ime_once_without_stale_retry_leakage() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut query = surface("query");
    let mut replacement = surface("replacement");
    let _ = query.apply_action(TextSurfaceAction::SetFocus(true));
    let late_discard = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut query_events = Vec::new();
    let mut replacement_events = Vec::new();
    let mut passes = 0;

    let mut output = context.run_ui(
        raw_input(vec![
            egui::Event::Text("late text".into()),
            egui::Event::Ime(egui::ImeEvent::Commit("late ime".into())),
        ]),
        |ui| {
            query_events.push(
                adapter
                    .show(ui, &mut query, &raster_style(), &paint_style())
                    .expect("query surface renders")
                    .events,
            );
            replacement_events.push(
                adapter
                    .show(ui, &mut replacement, &raster_style(), &paint_style())
                    .expect("replacement surface renders")
                    .events,
            );
            let late_discard = std::sync::Arc::clone(&late_discard);
            ui.ctx().on_end_pass(
                "test late public text replay discard",
                std::sync::Arc::new(move |ui| {
                    if late_discard.swap(false, std::sync::atomic::Ordering::AcqRel) {
                        ui.ctx().request_discard("late public text replay discard");
                    }
                }),
            );
            passes += 1;
        },
    );
    output.textures_delta.clear();

    assert_eq!(passes, 2);
    assert_eq!(
        query_events[1]
            .iter()
            .filter(|event| matches!(
                event,
                TextSurfaceEvent::TextArea(TextAreaEvent::TextInput(value)) if value == "late text"
            ))
            .count(),
        1
    );
    assert_eq!(
        query_events[1]
            .iter()
            .filter(|event| matches!(
                event,
                TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(value)) if value == "late ime"
            ))
            .count(),
        1
    );
    assert!(replacement_events.iter().all(Vec::is_empty));

    let mut output = context.run_ui(secondary_viewport_input(), |_| {});
    output.textures_delta.clear();

    let mut retry_events = Vec::new();
    let mut retry_passes = 0;
    let mut output = context.run_ui(raw_input(Vec::new()), |ui| {
        retry_events.push(
            adapter
                .show(ui, &mut query, &raster_style(), &paint_style())
                .expect("query surface renders")
                .events,
        );
        let replacement_events = adapter
            .show(ui, &mut replacement, &raster_style(), &paint_style())
            .expect("replacement surface renders")
            .events;
        assert!(replacement_events.is_empty());
        if retry_passes == 0 {
            ui.ctx().request_discard("unrelated root retry");
        }
        retry_passes += 1;
    });
    output.textures_delta.clear();
    assert_eq!(retry_passes, 2);
    assert!(retry_events.iter().all(Vec::is_empty));
}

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

fn surface(label: &str) -> TextSurface {
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new(label).value(""),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ))
}

fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(VIEWPORT_WIDTH as f32, (VIEWPORT_HEIGHT * 2) as f32),
        )),
        events,
        ..egui::RawInput::default()
    }
}

fn secondary_viewport_input() -> egui::RawInput {
    let viewport = egui::ViewportId::from_hash_of("late-public-text-replay-secondary");
    let mut input = egui::RawInput {
        viewport_id: viewport,
        ..egui::RawInput::default()
    };
    input
        .viewports
        .insert(viewport, egui::ViewportInfo::default());
    input
}

fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: String::from("replay-contract"),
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
        background_rgba: [0, 0, 0, 255],
        gutter_background_rgba: [0, 0, 0, 255],
        gutter_paints: Vec::new(),
        selection_rgba: [64, 96, 160, 255],
        preedit_rgba: [255, 192, 64, 255],
        caret_rgba: TEXT_COLOR,
        annotation_paints: Vec::new(),
    }
}
