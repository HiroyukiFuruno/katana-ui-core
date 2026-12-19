#![cfg(feature = "egui")]

#[path = "text_command_surface/fixtures.rs"]
mod fixtures;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceRoot,
    EguiTextCommandSurfaceRootEventBatchForwardError,
    EguiTextCommandSurfaceRootEventDispatchReceipt, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootOutput, KucInteractionActionClass, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeToolbar, FloatingCommandToolbarVisibility,
};

use katana_ui_core::molecule::selection::ContextMenuItemKind;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

// This test intentionally uses only the public facade, as a separate consumer crate would.
// The event payload remains inaccessible; only the typed dispatch receipt is retained.
struct PublicDispatchConsumer {
    transport: Option<EguiTextCommandSurfaceRootEventTransport>,
}

struct PublicDispatcher {
    calls: usize,
}

struct RecordingForwarder {
    calls: usize,
    transport: Option<EguiTextCommandSurfaceRootEventTransport>,
}

#[path = "egui_text_command_root_contract/child_public_root.rs"]
mod child_public_root;

#[path = "egui_text_command_root_contract/locator_root_all.rs"]
mod locator_root_all;
use locator_root_all::{accesskit_has_label, use_all_fixture_contracts};

#[path = "egui_text_command_root_contract/selected_text_surface.rs"]
mod selected_text_surface;
use selected_text_surface::selected_text_surface;

#[path = "egui_text_command_root_contract/render_actual_input.rs"]
mod render_actual_input;
use render_actual_input::{
    raw_input_snapshot, render, render_actual, render_actual_in_central_panel,
};

#[path = "egui_text_command_root_contract/locator_root.rs"]
mod locator_root;

#[path = "egui_text_command_root_contract/public_dispatch_root.rs"]
mod public_dispatch_root;
use public_dispatch_root::{root, root_with_identity};
