const SEARCH_TRACE_STEP_LIMIT: usize = 7;

fn replace_input_point(
    initial: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) -> egui::Pos2 {
    let canvas = initial.evidence_composite.canvas.ui_rect();
    assert!(canvas.width <= SESSION_TEST_VIEWPORT_SIZE.x as u32);
    assert!(canvas.height <= SESSION_TEST_VIEWPORT_SIZE.y as u32);
    let bounds = initial
        .search_record
        .as_ref()
        .and_then(|record| record.replace.as_ref())
        .expect("visible replace input")
        .frame
        .content_bounds;
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

fn toggle_match_case(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    session: &FullTextCommandSurfaceScenarioSession,
    initial: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    let match_case = initial
        .search_record
        .as_ref()
        .and_then(|record| {
            record
                .controls
                .iter()
                .find(|control| control.control_id.ends_with(":match-case"))
        })
        .expect("search exposes match-case control")
        .bounds;
    let pointer = egui::pos2(
        match_case.x as f32 + match_case.width as f32 / 2.0,
        match_case.y as f32 + match_case.height as f32 / 2.0,
    );
    let pointer_event = |pressed| egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = render_and_forward(
        context,
        root,
        session.synchronize_lease().expect("match-case press lease"),
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(pointer), pointer_event(true)],
            ..egui::RawInput::default()
        },
    );
    render_and_forward(
        context,
        root,
        session
            .synchronize_lease()
            .expect("match-case release lease"),
        egui::RawInput {
            events: vec![pointer_event(false)],
            ..egui::RawInput::default()
        },
    )
}

fn replace_input_root() -> crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot {
    let mut presentation = super::scenario::presentation(FullTextCommandSurfaceScenarioId::Find);
    let search = presentation.search.as_mut().expect("find search");
    search.value.replace_mode = ReplaceMode::Visible;
    search.value.capabilities.replace = CommandChromeCapability::available();
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"scenario-replace-target",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("replace token");
    EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("replace root retains")
}

fn search_primary_pointer(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

#[path = "interaction/search_physical_trace.rs"]
mod search_physical_trace;
