use super::*;

pub(super) fn run_frame_with_full_output(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
) -> Result<(egui::FullOutput, EguiTextSurfaceOutput), EguiTextSurfaceError> {
    run_frame_with_full_output_and_enabled(context, adapter, surface, events, true)
}

pub(super) fn run_frame_with_full_output_and_enabled(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    enabled: bool,
) -> Result<(egui::FullOutput, EguiTextSurfaceOutput), EguiTextSurfaceError> {
    let mut result = None;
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
            if !enabled {
                ui.disable();
            }
            result = Some(adapter.show(ui, surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    Ok((
        full_output,
        result.ok_or(EguiTextSurfaceError::FrameNotProduced)??,
    ))
}

pub(super) fn run_frame_with_full_output_and_paint_style(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    style: &TextSurfacePaintStyle,
) -> Result<(egui::FullOutput, EguiTextSurfaceOutput), EguiTextSurfaceError> {
    let mut result = None;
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
            result = Some(adapter.show(ui, surface, &raster_style(), style));
        },
    );
    full_output.textures_delta.clear();
    Ok((
        full_output,
        result.ok_or(EguiTextSurfaceError::FrameNotProduced)??,
    ))
}

pub(super) fn run_frame_with_clip(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    clip: egui::Rect,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            ui.set_clip_rect(clip);
            result = Some(adapter.show(ui, surface, &raster_style(), &paint_style()));
        },
    );
    output.textures_delta.clear();
    result.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}

pub(super) fn assert_gutter_fill_color(
    output: &EguiTextSurfaceOutput,
    bounds: katana_ui_core::render_model::UiRect,
    color: [u8; 4],
) {
    assert!(
        output
            .artifact
            .paint_plan
            .operations
            .iter()
            .any(|operation| {
                matches!(
                    (&operation.layer, &operation.kind),
                    (
                        EguiTextSurfaceDrawLayer::Gutter,
                        TextSurfacePaintOperationKind::Fill {
                            bounds: operation_bounds,
                            color_rgba,
                        },
                    ) if *operation_bounds == bounds && *color_rgba == color
                )
            })
    );
}

pub(super) fn run_frame_with_full_output_and_screen_rect(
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
        |ui| {
            result = Some(adapter.show(ui, surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    Ok((
        full_output,
        result.ok_or(EguiTextSurfaceError::FrameNotProduced)??,
    ))
}
