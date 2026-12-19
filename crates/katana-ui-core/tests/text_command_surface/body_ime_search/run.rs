use super::*;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceOutput, TextCommandSurfaceStyle,
};

#[path = "run/create.rs"]
mod create;
#[path = "run/dropdown_close.rs"]
mod dropdown_close;
#[path = "run/move_selection.rs"]
mod move_selection;
#[path = "run/selected_accesskit.rs"]
mod selected_accesskit;
#[path = "run/synchronize.rs"]
mod synchronize;

struct RunHarness {
    context: egui::Context,
    adapter: EguiTextCommandSurfaceAdapter,
    surface: EguiTextCommandSurface,
    style: TextCommandSurfaceStyle,
    initial_text: String,
    initial: EguiTextCommandSurfaceOutput,
    selected_anchor: katana_ui_core::render_model::UiRect,
    selected_panel: katana_ui_core::render_model::UiRect,
    selected_floating_id: String,
    selected_surface_id: String,
    selected_toolbar_action_id: String,
    selected_search_id: String,
    selected_trigger: Option<egui::Pos2>,
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = create::create()?;
    synchronize::synchronize(&mut state)?;
    move_selection::move_selection(&mut state)?;
    dropdown_close::dropdown_close(&mut state)
}
