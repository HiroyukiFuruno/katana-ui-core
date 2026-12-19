use super::command_chrome_artifact::EguiCommandChromeSearchArtifactFrame;

use super::command_chrome_paint::paint_command_chrome;

use super::command_chrome_search_controls::show_controls;

use super::command_chrome_search_interaction::{
    query_input_policy, raw_input_has_ime_event, raw_input_has_plain_enter,
};

use super::command_chrome_search_paint::build_search_paint_plan;

use super::command_chrome_types::{
    EguiCommandChromeAdapter, EguiCommandChromeError, EguiCommandChromeSearchOutput,
    EguiCommandChromeSearchStyle, SearchSurfaceState,
};

use crate::egui::text_surface::{EguiTextSurfaceInputPolicy, EguiTextSurfaceKey};

use crate::molecule::command_chrome::CommandChromeSearchStrip;

use crate::molecule::structured::ReplaceMode;

#[path = "command_chrome_search_support.rs"]
mod support;

use support::{SearchStripRender, search_events, search_record, show_input};

#[derive(Clone, Copy)]
struct SearchInputState {
    replace_visible: bool,
    query_was_focused: bool,
    replace_was_focused: bool,
    raw_ime_event: bool,
    non_query_enter_navigation: bool,
}

#[path = "command_chrome_search/render_search_strip_inputs.rs"]
mod render_search_strip_inputs;

#[path = "command_chrome_search/search_strip_show.rs"]
mod search_strip_show;
