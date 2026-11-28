use super::super::types::{DiagnosticsListPaintPlan, EguiDiagnosticsListOutput};
use super::EguiDiagnosticsListAdapter;
use crate::molecule::DiagnosticsList;
use crate::render_model::UiRect;
const VIEWPORT_WIDTH: u32 = 200;
const VIEWPORT_HEIGHT: u32 = 40;
const ROW_HEIGHT: f32 = 20.0;

pub(super) fn keyboard_frame(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
    key: egui::Key,
) -> EguiDiagnosticsListOutput {
    let mut output = EguiDiagnosticsListOutput {
        events: Vec::new(),
        paint_plan: DiagnosticsListPaintPlan {
            surface_bounds: UiRect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
            operations: Vec::new(),
        },
    };

    let mut full_output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..egui::RawInput::default()
        },
        |ui| {
            adapter.process_keyboard(
                ui,
                &mut output,
                &[ROW_HEIGHT],
                egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(VIEWPORT_WIDTH as f32, VIEWPORT_HEIGHT as f32),
                ),
                0.0,
                diagnostics,
            );
        },
    );
    full_output.textures_delta.clear();
    output
}
