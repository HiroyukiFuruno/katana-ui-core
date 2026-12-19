use super::*;

pub(super) fn styles() -> (TextSurfaceRasterStyle, TextSurfacePaintStyle) {
    (
        TextSurfaceRasterStyle::new(
            FontToken {
                name: "issue-selection".into(),
                family: FontFamily::Monospace,
                size: 16.0,
                weight: 400,
            },
            [235, 235, 235, 255],
            24.0,
        ),
        TextSurfacePaintStyle {
            background_rgba: [24, 24, 24, 255],
            gutter_background_rgba: [32, 32, 32, 255],
            gutter_paints: Vec::new(),
            selection_rgba: [64, 96, 160, 180],
            preedit_rgba: [255, 196, 64, 255],
            caret_rgba: [255, 255, 255, 255],
            annotation_paints: Vec::new(),
        },
    )
}

pub(super) fn frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
    let (raster, paint) = styles();
    let mut output = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 640.0),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                output = Some(adapter.show(ui, surface, &raster, &paint));
            });
        },
    );
    full_output.textures_delta.clear();
    output.expect("adapter output")
}

pub(super) fn surface(value: &str) -> TextSurface {
    TextSurface::new(TextSurfaceProps::new(
        TextArea::new("issue-selection").value(value),
        UiTextSpan::emoji_marked_spans(value, Default::default()),
        TextSurfaceViewport::new(0, 0, 900, 640),
    ))
}

pub(super) fn last_selection_event(output: &EguiTextSurfaceOutput) -> Option<(usize, usize)> {
    output.events.iter().rev().find_map(|event| match event {
        TextSurfaceEvent::SelectionChanged {
            selection_start,
            selection_end,
        } => Some((*selection_start, *selection_end)),
        _ => None,
    })
}

pub(super) fn echo(surface: &mut TextSurface) {
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.value = surface.state().text_area.value.clone();
    presentation.selection_start = surface.state().text_area.selection.start;
    presentation.selection_end = surface.state().text_area.selection.end;
    let _ = surface.synchronize_presentation(presentation);
}

#[test]
fn raw_input_emoji_edit_publishes_final_selection_and_controlled_echo()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = surface("日本語⭐️");
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection::collapsed(3),
    )));
    let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let edited = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Text("⭐️".into())],
    )?;
    assert_eq!(surface.state().text_area.value, "日⭐️本語⭐️");
    assert_eq!(surface.state().text_area.selection.start, 9);
    assert!(edited.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::SelectionChanged {
            selection_start: 9,
            selection_end: 9
        }
    )));
    let mut echo = TextSurfacePresentation::from_props(surface.props());
    echo.value = "日⭐️本語⭐️".into();
    echo.selection_start = 9;
    echo.selection_end = 9;
    let _ = surface.synchronize_presentation(echo);
    for _ in 0..2 {
        let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;
        assert_eq!(surface.state().text_area.selection.start, 9);
        assert_eq!(surface.state().text_area.selection.end, 9);
    }
    Ok(())
}

#[test]
fn readonly_and_disabled_reject_raw_text_input() -> Result<(), Box<dyn std::error::Error>> {
    for area in [
        TextArea::new("readonly").value("日本語⭐️").readonly(true),
        TextArea::new("disabled").value("日本語⭐️").disabled(true),
    ] {
        let context = egui::Context::default();
        let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
        let mut surface = TextSurface::new(TextSurfaceProps::new(
            area,
            vec![UiTextSpan::plain("日本語⭐️")],
            TextSurfaceViewport::new(0, 0, 900, 640),
        ));
        let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;
        let _ = frame(
            &context,
            &mut adapter,
            &mut surface,
            vec![egui::Event::Text("⭐️".into())],
        )?;
        assert_eq!(surface.state().text_area.value, "日本語⭐️");
    }
    Ok(())
}
