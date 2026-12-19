#![cfg(feature = "egui")]

use katana_ui_core::atom::{TextArea, TextAreaEvent};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, KucRootEventBatchForwarder, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::{cell::RefCell, rc::Rc};

struct Forwarder;

struct Fixture {
    context: egui::Context,
    root: EguiTextCommandSurfaceHostRoot,
    events: Rc<RefCell<Vec<TextSurfaceEvent>>>,
    foreign_value: String,
    last_selection: Option<(usize, usize)>,
    last_value: Option<String>,
}

#[path = "egui_root_editing_issue_contract/navigation.rs"]
mod navigation;

#[path = "egui_root_editing_issue_contract/input_policy.rs"]
mod input_policy;

#[path = "egui_root_editing_issue_contract/ime_binding.rs"]
mod ime_binding;

#[path = "egui_root_editing_issue_contract/deletion.rs"]
mod deletion;

#[path = "egui_root_editing_issue_contract/lease.rs"]
mod lease;
use lease::{changed_values, key, lease, preedit};

#[path = "egui_root_editing_issue_contract/frame_presentation.rs"]
mod frame_presentation;
use frame_presentation::presentation;
