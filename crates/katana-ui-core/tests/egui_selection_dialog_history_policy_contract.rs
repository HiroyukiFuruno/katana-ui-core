#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    FileSelectionProjection, KucDialogControls, KucDialogTarget, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, SearchQueryArrowKeyPolicy, SearchQueryHistoryDirection,
    SearchResultMode, SearchResultProjection, SearchResultRow, SelectionDialogEvent,
    SelectionDialogOperation, SelectionDialogProjection, SelectionDialogProjectionLease,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::ContextMenuEvent;

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Default)]
struct Host {
    operations: Vec<SelectionDialogOperation>,
    text_changes: Vec<String>,
}

#[path = "egui_selection_dialog_history_policy_contract/draft_history_query.rs"]
mod draft_history_query;

#[path = "egui_selection_dialog_history_policy_contract/history_disabled_not.rs"]
mod history_disabled_not;

#[path = "egui_selection_dialog_history_policy_contract/lease_mode_projection.rs"]
mod lease_mode_projection;
use lease_mode_projection::{controls, lease, projection, row};

#[path = "egui_selection_dialog_history_policy_contract/history.rs"]
mod history;

#[path = "egui_selection_dialog_history_policy_contract/ax_focus_history.rs"]
mod ax_focus_history;
use ax_focus_history::{ax_click, ax_focus_text_input};

#[path = "egui_selection_dialog_history_policy_contract/host.rs"]
mod host;
use host::{frame, key, root, target};
