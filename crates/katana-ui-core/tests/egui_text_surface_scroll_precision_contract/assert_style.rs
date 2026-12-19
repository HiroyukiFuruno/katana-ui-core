use super::*;

pub(super) fn source() -> String {
    [
        "日本語 ⭐️",
        "二行目",
        "三行目",
        "四行目",
        "五行目",
        "六行目",
        "七行目",
        "八行目",
        "九行目",
        "十行目",
        "十一行目",
        "十二行目",
    ]
    .join("\n")
}

pub(super) fn assert_acknowledgement(output: &EguiTextSurfaceOutput, token: &str, scroll_y: i32) {
    let acknowledgements = output
        .events
        .iter()
        .filter(|event| matches!(
            event,
            TextSurfaceEvent::ScrollRequestAcknowledged(value)
                if value.token.as_str() == token && value.target_bounds.is_none() && value.scroll_y == scroll_y
        ))
        .count();
    assert_eq!(1, acknowledgements);
    assert_eq!(output.events, output.artifact.events);
    assert_eq!(scroll_y, output.record.frame.viewport.scroll_y);
}

pub(super) fn is_scroll_request_event(event: &TextSurfaceEvent) -> bool {
    matches!(
        event,
        TextSurfaceEvent::ScrollRequestAcknowledged(_)
            | TextSurfaceEvent::ScrollRequestRejected { .. }
    )
}

pub(super) fn assert_accesskit_text_input(full_output: &egui::FullOutput) {
    assert!(
        full_output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| update
                .nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput))
    );
}

pub(super) fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    screen_rect: egui::Rect,
) -> Result<(egui::FullOutput, EguiTextSurfaceOutput), EguiTextSurfaceError> {
    let mut result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(screen_rect),
            events,
            ..egui::RawInput::default()
        },
        |ui| result = Some(adapter.show(ui, surface, &raster_style(), &paint_style())),
    );
    full_output.textures_delta.clear();
    Ok((
        full_output,
        result.ok_or(EguiTextSurfaceError::FrameNotProduced)??,
    ))
}

pub(super) fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

pub(super) fn raster_style() -> TextSurfaceRasterStyle {
    TextSurfaceRasterStyle::new(
        FontToken {
            name: "scroll-precision".to_string(),
            family: FontFamily::Monospace,
            size: FONT_SIZE,
            weight: FONT_WEIGHT,
        },
        TEXT_COLOR,
        LINE_HEIGHT,
    )
}

pub(super) fn paint_style() -> TextSurfacePaintStyle {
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
