use super::{
    DRAG_END_OFFSET_X, GUTTER_WIDTH, IME_CARET_OFFSET_X, SCRIPT_POINTER_Y, TEXT_ORIGIN_OFFSET_X,
    TextSurfaceScriptStep, WHEEL_LINE_MULTIPLIER, ime_and_context_steps, script_line_height,
};

pub(in super::super) fn scripted_steps() -> Vec<TextSurfaceScriptStep> {
    let text_origin = point(TEXT_ORIGIN_OFFSET_X);
    let drag_end = point(DRAG_END_OFFSET_X);
    let ime_caret = point(IME_CARET_OFFSET_X);
    let mut steps = initial_and_selection_steps(text_origin, drag_end);
    steps.extend(editing_and_context_steps(drag_end, ime_caret));
    steps
}

pub(super) fn initial_and_selection_steps(
    text_origin: egui::Pos2,
    drag_end: egui::Pos2,
) -> Vec<TextSurfaceScriptStep> {
    let mut steps = focus_steps(text_origin);
    steps.extend(selection_steps(text_origin, drag_end));
    steps
}

pub(super) fn focus_steps(text_origin: egui::Pos2) -> Vec<TextSurfaceScriptStep> {
    vec![
        TextSurfaceScriptStep {
            name: "idle",
            events: Vec::new(),
        },
        TextSurfaceScriptStep {
            name: "hover",
            events: vec![egui::Event::PointerMoved(text_origin)],
        },
        TextSurfaceScriptStep {
            name: "focus-press",
            events: vec![pointer_button(
                text_origin,
                egui::PointerButton::Primary,
                true,
            )],
        },
        TextSurfaceScriptStep {
            name: "focus-release",
            events: vec![pointer_button(
                text_origin,
                egui::PointerButton::Primary,
                false,
            )],
        },
        TextSurfaceScriptStep {
            name: "focus-sync",
            events: Vec::new(),
        },
    ]
}

pub(super) fn selection_steps(
    text_origin: egui::Pos2,
    drag_end: egui::Pos2,
) -> Vec<TextSurfaceScriptStep> {
    vec![
        TextSurfaceScriptStep {
            name: "selection-press",
            events: vec![pointer_button(
                text_origin,
                egui::PointerButton::Primary,
                true,
            )],
        },
        TextSurfaceScriptStep {
            name: "selection-drag",
            events: vec![egui::Event::PointerMoved(drag_end)],
        },
        TextSurfaceScriptStep {
            name: "selection-release",
            events: vec![pointer_button(
                drag_end,
                egui::PointerButton::Primary,
                false,
            )],
        },
        TextSurfaceScriptStep {
            name: "select-all",
            events: vec![key_event(egui::Key::A, command_modifiers())],
        },
    ]
}

pub(super) fn editing_and_context_steps(
    drag_end: egui::Pos2,
    ime_caret: egui::Pos2,
) -> Vec<TextSurfaceScriptStep> {
    let mut steps = editing_steps(drag_end);
    steps.extend(ime_and_context_steps(drag_end, ime_caret));
    steps
}

pub(super) fn editing_steps(drag_end: egui::Pos2) -> Vec<TextSurfaceScriptStep> {
    vec![
        TextSurfaceScriptStep {
            name: "copy",
            events: vec![egui::Event::Copy],
        },
        TextSurfaceScriptStep {
            name: "history-undo",
            events: vec![key_event(egui::Key::Z, command_modifiers())],
        },
        TextSurfaceScriptStep {
            name: "wheel-scroll",
            events: vec![
                egui::Event::PointerMoved(drag_end),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, script_line_height() * WHEEL_LINE_MULTIPLIER),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::default(),
                },
            ],
        },
    ]
}

pub(super) fn point(offset_x: f32) -> egui::Pos2 {
    egui::pos2(GUTTER_WIDTH as f32 + offset_x, SCRIPT_POINTER_Y)
}

pub(super) fn pointer_button(
    pos: egui::Pos2,
    button: egui::PointerButton,
    pressed: bool,
) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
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

pub(super) fn command_modifiers() -> egui::Modifiers {
    egui::Modifiers {
        command: true,
        ..egui::Modifiers::default()
    }
}
