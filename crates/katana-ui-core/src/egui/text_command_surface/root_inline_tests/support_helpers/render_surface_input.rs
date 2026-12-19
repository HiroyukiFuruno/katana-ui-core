use super::*;

impl EguiTextSurfaceForTest {
    pub(super) fn surface() -> crate::text_surface::TextSurface {
        let mut props = TextSurfaceProps::new(
            TextArea::new("collision-text").value("本文 ⭐️"),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, ROOT_FRAME_WIDTH_PX, ROOT_FRAME_HEIGHT_PX),
        );
        props.accessibility_label = "collision text".to_owned();
        TextSurface::new(props)
    }
}

pub(super) fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input(context, root, egui::RawInput::default())
}

pub(super) fn render_with_input(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    input: egui::RawInput,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input_at_size(
        context,
        root,
        input,
        egui::vec2(ROOT_FRAME_WIDTH, ROOT_FRAME_HEIGHT),
    )
}

pub(super) fn render_with_input_at_size(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    input: egui::RawInput,
    size: egui::Vec2,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    let style = TextCommandSurfaceStyle::standard()?;
    let mut output = None;
    let mut platform_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..input
        },
        |ui| output = Some(root.show(ui, &style)),
    );
    platform_output.textures_delta.clear();
    output.ok_or_else(|| {
        EguiTextCommandSurfaceRootError::Serialization("root frame missing".to_owned())
    })?
}

pub(super) fn render_with_platform_output(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    input: egui::RawInput,
) -> Result<(egui::FullOutput, EguiTextCommandSurfaceRootOutput), EguiTextCommandSurfaceRootError> {
    let style = TextCommandSurfaceStyle::standard()?;
    let mut root_output = None;
    let mut platform_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(ROOT_FRAME_WIDTH, ROOT_FRAME_HEIGHT),
            )),
            ..input
        },
        |ui| root_output = Some(root.show(ui, &style)),
    );
    platform_output.textures_delta.clear();
    Ok((
        platform_output,
        root_output.ok_or_else(|| {
            EguiTextCommandSurfaceRootError::Serialization("root frame missing".to_owned())
        })??,
    ))
}

pub(super) fn selected_surface() -> crate::text_surface::TextSurface {
    let value = "選択範囲 ⭐️";
    let mut props = TextSurfaceProps::new(
        TextArea::new("selected-text").value(value),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, ROOT_FRAME_WIDTH_PX, ROOT_FRAME_HEIGHT_PX),
    );
    props.accessibility_label = "selected text".to_owned();
    let mut presentation = crate::text_surface::TextSurfacePresentation::from_props(&props);
    presentation.selection_start = 0;
    presentation.selection_end = value.len();
    let mut surface = TextSurface::new(props);
    assert!(surface.synchronize_presentation(presentation));
    surface
}

pub(super) fn context_for_test() -> egui::Context {
    egui::Context::default()
}

pub(super) fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn secondary_pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

pub(super) fn click_primary_action(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    position: egui::Pos2,
) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![pointer_button(position, true)],
            ..egui::RawInput::default()
        },
    )?;
    render_with_input(
        context,
        root,
        egui::RawInput {
            events: vec![pointer_button(position, false)],
            ..egui::RawInput::default()
        },
    )
}
