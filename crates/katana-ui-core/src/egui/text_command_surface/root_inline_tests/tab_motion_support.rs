use super::*;

pub(super) fn render_compact_frame_at_time(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    time: f64,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input_at_size(
        context,
        root,
        egui::RawInput {
            time: Some(time),
            ..egui::RawInput::default()
        },
        egui::vec2(COMPACT_ROOT_WIDTH, ROOT_FRAME_HEIGHT),
    )
}

pub(super) fn scroll_tab_strip_horizontally(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input_at_size(
        context,
        root,
        egui::RawInput {
            time: Some(2.0),
            events: vec![
                egui::Event::PointerMoved(egui::pos2(
                    HORIZONTAL_SCROLL_POINTER_X,
                    TAB_STRIP_POINTER_Y,
                )),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(-160.0, 0.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..egui::RawInput::default()
        },
        egui::vec2(COMPACT_ROOT_WIDTH, ROOT_FRAME_HEIGHT),
    )
}

pub(super) fn start_tab_drag(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    source: egui::Pos2,
    destination: egui::Pos2,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![pointer_button(source, true)],
            ..egui::RawInput::default()
        },
    )?;
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(destination)],
            ..egui::RawInput::default()
        },
    )
}

pub(super) fn finish_tab_drag(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    destination: egui::Pos2,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(destination),
                pointer_button(destination, false),
            ],
            ..egui::RawInput::default()
        },
    )
}
