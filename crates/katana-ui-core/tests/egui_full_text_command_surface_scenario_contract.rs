#![cfg(feature = "egui")]

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    FullTextCommandSurfaceScenarioFactory, FullTextCommandSurfaceScenarioId,
    KucInteractionActionClass, KucInteractionSelector, KucRootEventBatchContext,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};

use std::cell::RefCell;

use std::rc::Rc;

const IDS: [FullTextCommandSurfaceScenarioId; 6] = [
    FullTextCommandSurfaceScenarioId::Resting,
    FullTextCommandSurfaceScenarioId::Selection,
    FullTextCommandSurfaceScenarioId::Find,
    FullTextCommandSurfaceScenarioId::Context,
    FullTextCommandSurfaceScenarioId::Readonly,
    FullTextCommandSurfaceScenarioId::ResizeScrollIme,
];

const RICH_AUTHORING_ACTION_IDS: [&str; 12] = [
    "kuc.rich.inline-strong",
    "kuc.rich.inline-italic",
    "kuc.rich.inline-strike",
    "kuc.rich.inline-code",
    "kuc.rich.heading-one",
    "kuc.rich.heading-two",
    "kuc.rich.heading-three",
    "kuc.rich.list-unordered",
    "kuc.rich.list-ordered",
    "kuc.rich.blockquote",
    "kuc.rich.block-code",
    "kuc.rich.media-image",
];

const FULL_SURFACE_WIDTH: u32 = 1280;

const FULL_SURFACE_HEIGHT: u32 = 720;

struct EventForwarder {
    transport: Option<EguiTextCommandSurfaceRootEventTransport>,
}

#[derive(Default)]
struct EventDispatcher {
    toolbar: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    search: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    context_menu: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
}

#[path = "egui_full_text_command_surface_scenario_contract/generic_language_dropdown_opens.rs"]
mod generic_language_dropdown_opens;

#[path = "egui_full_text_command_surface_scenario_contract/dropdown_generic_keyboard.rs"]
mod dropdown_generic_keyboard;

#[path = "egui_full_text_command_surface_scenario_contract/scenario_actual_context.rs"]
mod scenario_actual_context;

#[path = "egui_full_text_command_surface_scenario_contract/find_query_navigation_close.rs"]
mod find_query_navigation_close;

#[path = "egui_full_text_command_surface_scenario_contract/render_full_input.rs"]
mod render_full_input;
use render_full_input::{full_surface_input, key_input, render, render_frame};

#[path = "egui_full_text_command_surface_scenario_contract/event_dispatch_opaque.rs"]
mod event_dispatch_opaque;
use event_dispatch_opaque::dispatch_events;
