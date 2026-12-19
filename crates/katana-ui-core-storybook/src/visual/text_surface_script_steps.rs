use super::text_surface_fixture::{GUTTER_WIDTH, script_line_height};

use super::text_surface_script_types::TextSurfaceScriptStep;

const TEXT_ORIGIN_OFFSET_X: f32 = 32.0;

const DRAG_END_OFFSET_X: f32 = 152.0;

const IME_CARET_OFFSET_X: f32 = 48.0;

const SCRIPT_POINTER_Y: f32 = 12.0;

const WHEEL_LINE_MULTIPLIER: f32 = 3.0;

pub(super) const EXPECTED_SCRIPT_NAMES: [&str; 17] = [
    "idle",
    "hover",
    "focus-press",
    "focus-release",
    "focus-sync",
    "selection-press",
    "selection-drag",
    "selection-release",
    "select-all",
    "copy",
    "history-undo",
    "wheel-scroll",
    "ime-caret-press",
    "ime-caret-release",
    "ime-preedit-star",
    "ime-commit-star",
    "context-target",
];

fn ime_and_context_steps(
    drag_end: egui::Pos2,
    ime_caret: egui::Pos2,
) -> Vec<TextSurfaceScriptStep> {
    vec![
        TextSurfaceScriptStep {
            name: "ime-caret-press",
            events: vec![pointer_button(
                ime_caret,
                egui::PointerButton::Primary,
                true,
            )],
        },
        TextSurfaceScriptStep {
            name: "ime-caret-release",
            events: vec![pointer_button(
                ime_caret,
                egui::PointerButton::Primary,
                false,
            )],
        },
        TextSurfaceScriptStep {
            name: "ime-preedit-star",
            events: vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "⭐️".to_string(),
                active_range_chars: None,
            })],
        },
        TextSurfaceScriptStep {
            name: "ime-commit-star",
            events: vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
        },
        TextSurfaceScriptStep {
            name: "context-target",
            events: vec![
                egui::Event::PointerMoved(drag_end),
                pointer_button(drag_end, egui::PointerButton::Secondary, true),
                pointer_button(drag_end, egui::PointerButton::Secondary, false),
            ],
        },
    ]
}

#[path = "text_surface_script_steps/steps_selection_editing.rs"]
mod steps_selection_editing;
use steps_selection_editing::pointer_button;
pub(super) use steps_selection_editing::scripted_steps;
