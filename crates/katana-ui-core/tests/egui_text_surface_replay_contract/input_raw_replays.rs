use super::*;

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

pub(super) fn surface(label: &str) -> TextSurface {
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new(label).value(""),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ))
}

pub(super) fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(VIEWPORT_WIDTH as f32, (VIEWPORT_HEIGHT * 2) as f32),
        )),
        events,
        ..egui::RawInput::default()
    }
}

pub(super) fn secondary_viewport_input() -> egui::RawInput {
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

pub(super) fn raster_style() -> TextSurfaceRasterStyle {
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
