#![cfg(feature = "egui")]

use std::cell::RefCell;

use std::rc::Rc;

use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    EguiTextCommandSurfaceRootFactoryError, KucContextMenuEnabledResolverError,
    KucInteractionActionClass, KucInteractionSelector, KucOpaqueHostEffectBatch,
    KucRootEventBatchContext, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::{ContextMenuEvent, ContextMenuItemKind};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Default)]
struct Forwarder {
    context_events: usize,
    activations: Vec<String>,
}

#[path = "egui_context_menu_enabled_resolver_contract/escape_press_release_closes.rs"]
mod escape_press_release_closes;

#[path = "egui_context_menu_enabled_resolver_contract/item_event.rs"]
mod item_event;
use item_event::key_event;

#[path = "egui_context_menu_enabled_resolver_contract/failed_resolver_cannot_block.rs"]
mod failed_resolver_cannot_block;

#[path = "egui_context_menu_enabled_resolver_contract/forwarder.rs"]
mod forwarder;

#[path = "egui_context_menu_enabled_resolver_contract/lease_presentation_target.rs"]
mod lease_presentation_target;
use lease_presentation_target::{
    lease, lease_for_target, lease_for_target_with_presentation, lease_with_actions, presentation,
};

#[path = "egui_context_menu_enabled_resolver_contract/frame.rs"]
mod frame;
use frame::{frame, frame_with_parent_enabled, frame_with_texture_limit};

#[path = "egui_context_menu_enabled_resolver_contract/resolver_lease_without.rs"]
mod resolver_lease_without;

#[path = "egui_context_menu_enabled_resolver_contract/resolver_projects_enabled_state.rs"]
mod resolver_projects_enabled_state;
