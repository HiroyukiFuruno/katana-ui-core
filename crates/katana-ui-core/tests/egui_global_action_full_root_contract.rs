#![cfg(feature = "egui")]

use std::cell::RefCell;

use std::rc::Rc;

use std::time::Duration;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::TextCommandSurfaceStyle;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucDialogControls, KucDialogTarget, KucGlobalAction,
    KucGlobalActionEvent, KucGlobalActionFocusPolicy, KucGlobalActionTarget,
    KucGlobalActionsProjection, KucGlobalShortcut, KucRootEventBatchContext,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder, SearchResultMode,
    SearchResultProjection, SelectionDialogProjection, SelectionDialogProjectionLease,
};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

struct Forwarder(Option<EguiTextCommandSurfaceRootEventTransport>);

struct Dispatcher {
    seen: Vec<KucGlobalActionTarget>,
}

const IDLE_FRAME_LIMIT: usize = 32;

#[path = "egui_global_action_full_root_contract/shortcut_only.rs"]
mod shortcut_only;

#[path = "egui_global_action_full_root_contract/late_discard_replays_global.rs"]
mod late_discard_replays_global;

#[path = "egui_global_action_full_root_contract/native_global_hit_respects.rs"]
mod native_global_hit_respects;

#[path = "egui_global_action_full_root_contract/global.rs"]
mod global;

#[path = "egui_global_action_full_root_contract/global_menu_and_tab.rs"]
mod global_menu_and_tab;

#[path = "egui_global_action_full_root_contract/document.rs"]
mod document;

#[path = "egui_global_action_full_root_contract/global_menu_open.rs"]
mod global_menu_open;
use global_menu_open::assert_idle_repaint_delay;

#[path = "egui_global_action_full_root_contract/global_primary_action.rs"]
mod global_primary_action;

#[path = "egui_global_action_full_root_contract/text.rs"]
mod text;
use text::text_input_bounds;

#[path = "egui_global_action_full_root_contract/global_rejected_root.rs"]
mod global_rejected_root;

#[path = "egui_global_action_full_root_contract/then.rs"]
mod then;

#[path = "egui_global_action_full_root_contract/dialog_open_query.rs"]
mod dialog_open_query;
use dialog_open_query::open_query_dialog;

#[path = "egui_global_action_full_root_contract/frame.rs"]
mod frame;
use frame::{frame, frame_with_external_input, guarded_frame};

#[path = "egui_global_action_full_root_contract/button.rs"]
mod button;
use button::{assert_menu_and_shortcut_are_one_shot_at_scale, button, pointer};

#[path = "egui_global_action_full_root_contract/lease_presentation_global.rs"]
mod lease_presentation_global;
use lease_presentation_global::{
    lease, lease_case, lease_with_focus_policy, lease_with_search_action,
    lease_without_global_actions, presentation,
};

#[path = "egui_global_action_full_root_contract/stale_global_transport_rejects.rs"]
mod stale_global_transport_rejects;
