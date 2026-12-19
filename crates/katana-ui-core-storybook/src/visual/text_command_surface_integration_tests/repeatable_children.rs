use super::super::{assertions, facts, harness};

use crate::visual::{command_chrome_fixture, text_surface_fixture};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceOutput,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::CommandChromeFamilyId;

use katana_ui_core::text_surface::TextSurfaceEvent;

#[path = "narrow_search.rs"]
mod narrow_search;

const FRAME_BOUNDARY_OFFSET: f32 = 8.0;

type ScenarioResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(crate) struct RepeatableChildrenScenario;

#[path = "repeatable_children/content_text_repeatable.rs"]
mod content_text_repeatable;
use content_text_repeatable::surface_parts;

#[path = "repeatable_children/assert_open_floating.rs"]
mod assert_open_floating;
use assert_open_floating::{
    assert_open_accessibility_and_selection, assert_open_floating_artifact_contract,
    assert_outside_click_closes_floating,
};
