use super::*;

pub(super) fn run_root_frame(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    event: egui::Event,
) -> super::super::SanitizedDocumentRootFrame {
    let mut frame = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events: vec![event],
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("root show succeeds"));
            });
        },
    );
    frame.expect("frame exists")
}

pub(super) fn run_root_frame_events(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, super::super::SanitizedDocumentRootFrame) {
    let mut frame = None;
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
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("root show succeeds"));
            });
        },
    );
    output.textures_delta.clear();
    (output, frame.expect("frame exists"))
}

pub(super) fn select_floating_surface(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) -> (egui::FullOutput, super::super::SanitizedDocumentRootFrame) {
    let (_, initial) = run_root_frame_events(
        context,
        root,
        vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
    );
    let content_bounds = initial.output.evidence_text.record.frame.content_bounds;
    let start = egui::pos2(
        content_bounds.x as f32 + FLOATING_SURFACE_HORIZONTAL_OFFSET,
        content_bounds.y as f32 + content_bounds.height as f32 / 2.0,
    );
    let midpoint = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 / 2.0,
        start.y,
    );
    let end = egui::pos2(
        content_bounds.x as f32 + content_bounds.width as f32 - FLOATING_SURFACE_HORIZONTAL_OFFSET,
        start.y,
    );
    let _ = run_root_frame_events(context, root, vec![pointer_button(start, true)]);
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(midpoint)]);
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(end)]);
    run_root_frame_events(context, root, vec![pointer_button(end, false)])
}

pub(super) fn run_root_frame_result(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    events: Vec<egui::Event>,
) -> Result<super::super::SanitizedDocumentRootFrame, SanitizedDocumentRootFactoryError> {
    let mut frame = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui));
            });
        },
    );
    frame.expect("frame exists")
}

pub(super) fn secondary_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

pub(super) fn coverage_open_context_menu(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) -> (egui::FullOutput, super::super::SanitizedDocumentRootFrame) {
    let (_, initial) = run_root_frame_events(
        context,
        root,
        vec![egui::Event::PointerMoved(egui::Pos2::ZERO)],
    );
    let viewport = initial.output.evidence_text.record.frame.viewport_bounds;
    let point = egui::pos2(
        viewport.x as f32 + COVERAGE_CONTEXT_OPEN_X,
        viewport.y as f32 + COVERAGE_CONTEXT_OPEN_Y,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(point)]);
    let _ = run_root_frame_events(context, root, vec![secondary_button(point, true)]);
    run_root_frame_events(context, root, vec![secondary_button(point, false)])
}

pub(super) fn coverage_discard_root_frame(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    events: Vec<egui::Event>,
) -> super::super::SanitizedDocumentRootFrame {
    let mut frame = None;
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui).expect("root show succeeds"));
            });
        },
    );
    frame.expect("frame exists")
}
