#![cfg(feature = "egui")]

#[path = "support/tab_host_effects.rs"]
mod tab_host_effects;

use std::sync::{Arc, Mutex};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripProjectionLease,
    TabStripProposal, TabStripProposalPort, TabStripProposalPortError, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use tab_host_effects::{
    HostPort, button_bounds, button_bounds_all, frame, input, lease_for, lease_with_port,
    projection, projection_with_draggable_tabs, projection_with_group_actions,
    projection_with_group_menu, projection_with_popup, projection_with_popup_named, root_with_host,
    root_with_port,
};

const CLIPPED_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(4.0, 4.0);

const FOREGROUND_POINTER_OFFSET: egui::Vec2 = egui::vec2(4.0, 4.0);

const FOREGROUND_POINTER_SIZE: egui::Vec2 = egui::vec2(32.0, 24.0);

#[derive(Clone)]
struct CorrelatingPort {
    state: Arc<Mutex<tab_host_effects::HostState>>,
    accepted: Arc<Mutex<TabStripCorrelation>>,
    rejections: Arc<std::sync::atomic::AtomicUsize>,
}

#[derive(Clone)]
struct RejectOncePort {
    state: Arc<Mutex<tab_host_effects::HostState>>,
    reject_next: Arc<std::sync::atomic::AtomicBool>,
    router_markers: Arc<Mutex<Vec<TabStripCorrelation>>>,
}

#[path = "egui_tab_strip_host_effect_contract/token_with_body.rs"]
mod token_with_body;
use token_with_body::{
    draggable_projection_with_correlation, frame_with_record, text_input_value, token_with_body,
};

#[path = "egui_tab_strip_host_effect_contract/inline.rs"]
mod inline;

#[path = "egui_tab_strip_host_effect_contract/host_public_root.rs"]
mod host_public_root;

#[path = "egui_tab_strip_host_effect_contract/assert_invalid_tab_drag.rs"]
mod assert_invalid_tab_drag;
use assert_invalid_tab_drag::assert_invalid_tab_drag_clears_and_allows_next_drag;

#[path = "egui_tab_strip_host_effect_contract/menu_group_public.rs"]
mod menu_group_public;
use menu_group_public::click_menu_action;

#[path = "egui_tab_strip_host_effect_contract/public_root_actions_update.rs"]
mod public_root_actions_update;

#[path = "egui_tab_strip_host_effect_contract/tab_pointer_foreground.rs"]
mod tab_pointer_foreground;
use tab_pointer_foreground::ax_button_id;

#[path = "egui_tab_strip_host_effect_contract/public_root_keeps_drag.rs"]
mod public_root_keeps_drag;

#[path = "egui_tab_strip_host_effect_contract/public_root_escape_cancels.rs"]
mod public_root_escape_cancels;

#[path = "egui_tab_strip_host_effect_contract/inline_rename.rs"]
mod inline_rename;
use inline_rename::inline_rename_key_events;

#[path = "egui_tab_strip_host_effect_contract/parent_frame_accesskit.rs"]
mod parent_frame_accesskit;
use parent_frame_accesskit::{clipped_frame, primary_gesture};

#[path = "egui_tab_strip_host_effect_contract/public_root_ax.rs"]
mod public_root_ax;
use public_root_ax::{ax_activate, rightmost_ax_button_id};

#[path = "egui_tab_strip_host_effect_contract/old_public_root.rs"]
mod old_public_root;
use old_public_root::lease_with_body;

#[path = "egui_tab_strip_host_effect_contract/public_root_rehomes_open.rs"]
mod public_root_rehomes_open;

#[path = "egui_tab_strip_host_effect_contract/public_root_rejecting_drag.rs"]
mod public_root_rejecting_drag;

#[path = "egui_tab_strip_host_effect_contract/public_root_operationless_submenus.rs"]
mod public_root_operationless_submenus;
