use super::EguiCommandChromeAdapter;

use super::command_chrome_artifact::EguiCommandChromeFloatingArtifactFrame;

use super::command_chrome_floating_interaction::{
    escape_dismiss_events, floating_pointer_exclusions, floating_toolbar_events, hovered_tooltip,
    outside_dismiss_events,
};

use super::command_chrome_floating_paint::{TooltipPaintSource, build_floating_paint_plan};

use super::command_chrome_paint::paint_command_chrome;

use super::command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeError,
    EguiCommandChromeFloatingFrameRecord, EguiCommandChromeFloatingOutput, EguiCommandChromeOutput,
};

use crate::molecule::command_chrome::{FloatingCommandToolbar, FloatingCommandToolbarEvent};

use crate::render_model::UiRect;

const TOOLTIP_PADDING_PX: u32 = 6;

const FLOATING_SURFACE_ID: &str = "kuc-floating-command-chrome";

pub(super) const FLOATING_PANEL_PADDING_PX: u32 = 10;

pub(super) const FLOATING_PANEL_BORDER_PX: u32 = 1;

pub(super) const FLOATING_PANEL_RADIUS_PX: u32 = 8;

#[path = "command_chrome_floating/floating_tooltip.rs"]
mod floating_tooltip;

#[path = "command_chrome_floating/floating_panel_show.rs"]
mod floating_panel_show;
