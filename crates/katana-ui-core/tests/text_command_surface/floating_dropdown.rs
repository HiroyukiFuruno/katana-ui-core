use super::super::{assertions, fixtures, harness};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter,
    EguiTextCommandSurfaceFloatingPresentation, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceSearchPresentation,
};

use katana_ui_core::molecule::command_chrome::FloatingCommandToolbarVisibility;

use katana_ui_core::text_surface::TextSurfacePresentation;

fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

#[path = "floating_dropdown/run.rs"]
mod run;
pub(crate) use run::run;

#[path = "floating_dropdown/last_item_run.rs"]
mod last_item_run;
pub(crate) use last_item_run::last_item_run;
