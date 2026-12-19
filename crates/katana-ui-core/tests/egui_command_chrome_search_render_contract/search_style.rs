use super::*;

pub(super) fn search_style() -> EguiCommandChromeSearchStyle {
    EguiCommandChromeSearchStyle {
        input_raster: TextSurfaceRasterStyle::new(
            FontToken {
                name: "input".to_string(),
                family: FontFamily::Monospace,
                size: 16.0,
                weight: 400,
            },
            [235, 235, 235, 255],
            24.0,
        ),
        input_paint: TextSurfacePaintStyle {
            background_rgba: [24, 24, 24, 255],
            gutter_background_rgba: [24, 24, 24, 255],
            gutter_paints: Vec::new(),
            selection_rgba: [64, 96, 160, 180],
            preedit_rgba: [255, 196, 64, 255],
            caret_rgba: [255, 255, 255, 255],
            annotation_paints: Vec::new(),
        },
        input_width_px: 192,
        input_height_px: 28,
        gap_px: 8,
        control_padding_px: 6,
        active_control_rgba: [64, 96, 160, 255],
    }
}

pub(super) fn run_frame_preserving_textures(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    strip: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    Result<
        EguiCommandChromeSearchOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
) {
    let mut output = None;
    let mut frame = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            output = Some(adapter.show_search_strip(
                ui,
                strip,
                &raster_style(),
                &paint_style(),
                &search_style(),
                false,
            ))
        },
    );
    let Some(output) = output else {
        frame.textures_delta.clear();
        panic!("the search strip did not produce an egui frame");
    };
    (frame, output)
}

pub(super) fn query_changes<'a>(
    events: &'a [CommandChromeSearchEvent],
    value: &'a str,
) -> impl Iterator<Item = &'a CommandChromeSearchEvent> {
    events.iter().filter(move |event| {
        matches!(event, CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged(current)
        } if current == value)
    })
}

pub(super) fn assert_navigation(
    output: Result<
        EguiCommandChromeSearchOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
    direction: SearchNavigationDirection,
) {
    assert!(
        expect_output(output)
            .events
            .contains(&CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::SearchNavigationRequested { direction },
            })
    );
}

pub(super) fn control_point(output: &EguiCommandChromeSearchOutput, suffix: &str) -> egui::Pos2 {
    output
        .record
        .controls
        .iter()
        .find(|control| control.control_id.ends_with(suffix))
        .map(|control| center(control.bounds))
        .unwrap_or_else(|| panic!("the search strip did not render {suffix}"))
}

pub(super) fn plan_has_fill(
    output: &EguiCommandChromeSearchOutput,
    layer: EguiCommandChromeDrawLayer,
    bounds: katana_ui_core::render_model::UiRect,
    color_rgba: [u8; 4],
) -> bool {
    output
        .artifact
        .paint_plan
        .operations
        .iter()
        .any(|operation| {
            operation.layer == layer
                && matches!(
                    operation.kind,
                    CommandChromePaintOperationKind::Fill {
                        bounds: operation_bounds,
                        color_rgba: operation_color,
                    } if operation_bounds == bounds && operation_color == color_rgba
                )
        })
}

pub(super) fn key_event(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
