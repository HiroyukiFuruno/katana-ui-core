use super::super::types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    EguiTextCommandSurfaceOutput, RootChildOutputs, TextCommandSurfaceStyle,
};

use crate::egui::command_chrome::{EguiCommandChromeAdapter, EguiCommandChromeError};

use crate::egui::text_surface::{
    EguiTextSurfaceInputPolicy, EguiTextSurfaceOutput, OrderedKeyboardInput,
};

use crate::interaction::placement::Rect;

use crate::molecule::command_chrome::{
    FloatingCommandToolbarPresentation, FloatingCommandToolbarVisibility,
};

use crate::render_model::UiRect;

use crate::text_surface::TextSurface;

#[path = "helpers/synchronize_floating_for_frame.rs"]
mod synchronize_floating_for_frame;

#[path = "helpers/show.rs"]
mod show;
pub(super) use show::finish_root_output;
use show::{caret_toolbar_visible, rect};
