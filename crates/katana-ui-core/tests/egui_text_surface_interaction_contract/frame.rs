use super::*;

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
    run_frame_with_policy(
        context,
        adapter,
        surface,
        events,
        &EguiTextSurfaceInputPolicy::default(),
    )
}

pub(super) fn complete_primary_click(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    point: egui::Pos2,
) -> Result<
    (
        EguiTextSurfaceOutput,
        EguiTextSurfaceOutput,
        EguiTextSurfaceOutput,
    ),
    EguiTextSurfaceError,
> {
    let hover = run_frame(
        context,
        adapter,
        surface,
        vec![egui::Event::PointerMoved(point)],
    )?;
    let press = run_frame(context, adapter, surface, vec![pointer_button(point, true)])?;
    let release = run_frame(
        context,
        adapter,
        surface,
        vec![pointer_button(point, false)],
    )?;
    Ok((hover, press, release))
}

pub(super) fn assert_no_gutter_activation(output: &EguiTextSurfaceOutput) {
    assert!(!output.events.iter().any(|event| {
        matches!(
            event,
            TextSurfaceEvent::GutterMarkerActivated { .. }
                | TextSurfaceEvent::GutterRowActivated { .. }
        )
    }));
}

pub(super) fn run_frame_with_raster_style(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    style: &TextSurfaceRasterStyle,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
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
            result = Some(adapter.show(ui, surface, style, &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    result.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}

pub(super) fn run_frame_with_paint_style(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    style: &TextSurfacePaintStyle,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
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
    result.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}

pub(super) fn run_frame_with_policy(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    input_policy: &EguiTextSurfaceInputPolicy,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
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
            result = Some(adapter.show_with_input_policy(
                ui,
                surface,
                &raster_style(),
                &paint_style(),
                input_policy,
            ));
        },
    );
    full_output.textures_delta.clear();
    result.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}

pub(super) fn run_frame_with_screen_rect(
    context: &egui::Context,
    adapter: &mut EguiTextSurfaceAdapter,
    surface: &mut TextSurface,
    events: Vec<egui::Event>,
    screen_rect: egui::Rect,
) -> Result<EguiTextSurfaceOutput, EguiTextSurfaceError> {
    let mut result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(screen_rect),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(adapter.show_with_input_policy(
                ui,
                surface,
                &raster_style(),
                &paint_style(),
                &EguiTextSurfaceInputPolicy::default(),
            ));
        },
    );
    full_output.textures_delta.clear();
    result.ok_or(EguiTextSurfaceError::FrameNotProduced)?
}
