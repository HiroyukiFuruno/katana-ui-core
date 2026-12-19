use super::super::super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};

use super::super::super::text_surface_fixture;

use super::super::context_menu_presentation;

use super::super::context_menu_surface_integration_support::{
    ContextMenuEvidence, accesskit_context_event, accesskit_labels, compose_evidence, escape_event,
    item_bounds, pointer_anchor, pointer_event, pointer_from_bounds, run_combined_frame,
    run_text_frame, shift_f10_event, text_root_id,
};

use katana_ui_core::egui::context_menu::{EguiContextMenuAdapter, EguiContextMenuOutput};

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, TextSurfaceContextTargetAnchor,
};

use katana_ui_core::molecule::selection::{ContextMenuCloseReason, ContextMenuEvent};

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_surface::TextSurfaceAction;

use std::io;

const OUTSIDE_MARGIN_PX: f32 = 8.0;

const OUTSIDE_X: f32 = FRAME_WIDTH - OUTSIDE_MARGIN_PX;

const OUTSIDE_Y: f32 = FRAME_HEIGHT - OUTSIDE_MARGIN_PX;

pub(super) struct ContextMenuStorybookState {
    context: egui::Context,
    text_adapter: EguiTextSurfaceAdapter,
    text_surface: katana_ui_core::text_surface::TextSurface,
    menu_adapter: EguiContextMenuAdapter,
}

#[cfg(test)]
#[path = "context_menu_surface_storybook_runner_state_tests.rs"]
mod context_menu_surface_storybook_runner_state_tests;

#[path = "context_menu_surface_storybook_runner_state/assert_outside_closures.rs"]
mod assert_outside_closures;

#[path = "context_menu_surface_storybook_runner_state/open_disabled_submenu.rs"]
mod open_disabled_submenu;
