use super::canvas::Canvas;

use super::command_chrome_runtime;

use super::modal;

use super::render;

use super::runtime::{StorybookRuntimeReport, StorybookVisualError, StorybookWindowRun};

use super::text_command_root_storybook;

use super::text_surface_runtime;

use super::types::StorybookVisual;

use super::window_cursor::StorybookCursorPort;

use super::window_frame::{
    apply_hover, present_for_window, render_frame_for_scale, render_frame_for_window_scale,
    storybook_scale_factor, window_height_for_canvas, window_width_for_canvas,
};

use super::window_interaction::StorybookWindowInput;

use super::window_interaction::{StorybookWindowState, apply_mouse_click, apply_scroll};

use super::window_keyboard::{StorybookKeyboardInput, apply_keyboard};

use super::window_modal_plan;

use super::window_mouse_trace::{self, MouseTraceWindow};

use super::window_options::{main_window_options, modal_window_options};

use super::window_pair::run_window_pair;

use super::window_text_caret::{show_active_text_caret, update_active_text_caret};

use minifb::Window;

use std::thread;

use std::time::Duration;

const MAIN_WINDOW_TITLE: &str = "katana-ui-core Storybook";

const MODAL_WINDOW_TITLE: &str = "katana-ui-core Modal";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StorybookWindowRuntime {
    Canvas,
    TextCommandRoot,
    TextSurface,
    CommandChrome,
}

trait StorybookRuntimeWindow:
    StorybookWindowInput + StorybookKeyboardInput + StorybookCursorPort + MouseTraceWindow
{
    type Error;

    fn is_open(&self) -> bool;
    fn update_frame(&mut self, frame: &Canvas) -> Result<(), Self::Error>;
    fn wait_for_next_frame(&mut self);
}

#[cfg(all(test, target_os = "linux"))]
#[path = "window_native_coverage_tests.rs"]
mod native_coverage_tests;

#[cfg(test)]
#[path = "window/tests.rs"]
mod tests;

#[path = "window/window_apply_runtime.rs"]
mod window_apply_runtime;
pub(in crate::visual) use window_apply_runtime::clear_hover_for_audit;
use window_apply_runtime::{run_single_window, window_state_for_selected_page_and_preset};

#[path = "window/window_page_create.rs"]
mod window_page_create;
#[cfg(test)]
use window_page_create::window_state_for_selected_page;

#[cfg(test)]
use window_apply_runtime::{apply_runtime_tick, apply_runtime_tick_for_frame};

#[cfg(test)]
use window_page_create::{finish_modal_window_run, window_runtime_for_page};
