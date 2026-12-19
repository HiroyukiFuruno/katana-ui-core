#![cfg(feature = "egui")]

#[path = "support/modal_tab_host.rs"]
mod modal_tab_host;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory, FileSelectionItem,
    FileSelectionProjection, KucDialogControls, KucDialogTarget, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, SearchFilterValidity, SearchModePresentation, SearchResultMode,
    SearchResultProjection, SearchResultRow, SelectionDialogEvent, SelectionDialogOperation,
    SelectionDialogProjection, SelectionDialogProjectionError, SelectionDialogProjectionLease,
    TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use katana_ui_core::molecule::selection::ContextMenuEvent;

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Host {
    operations: Vec<SelectionDialogOperation>,
    text_changes: Vec<String>,
}

#[path = "egui_selection_dialog_contract/selection_dialog_escape_returns.rs"]
mod selection_dialog_escape_returns;

#[path = "egui_selection_dialog_contract/search_dialog_filter_and.rs"]
mod search_dialog_filter_and;

#[path = "egui_selection_dialog_contract/search_dialog_search_click.rs"]
mod search_dialog_search_click;

#[path = "egui_selection_dialog_contract/file_dialog_pointer_activation.rs"]
mod file_dialog_pointer_activation;

#[path = "egui_selection_dialog_contract/search_dialog_routes_opaque.rs"]
mod search_dialog_routes_opaque;

#[path = "egui_selection_dialog_contract/search_dialog_ime_confirmation.rs"]
mod search_dialog_ime_confirmation;

#[path = "egui_selection_dialog_contract/dialog.rs"]
mod dialog;

#[path = "egui_selection_dialog_contract/invalid.rs"]
mod invalid;
use invalid::invalid_filter_line;

#[path = "egui_selection_dialog_contract/ax.rs"]
mod ax;
use ax::{ax_activate, ax_focus_text_input};

#[path = "egui_selection_dialog_contract/dialog_search.rs"]
mod dialog_search;

#[path = "egui_selection_dialog_contract/search_dialog_query_and.rs"]
mod search_dialog_query_and;
use search_dialog_query_and::ax_click;

#[path = "egui_selection_dialog_contract/root_host.rs"]
mod root_host;
use root_host::{controls, focused_root, frame, root, root_with_style, target};

#[path = "egui_selection_dialog_contract/texture_mode_dialog.rs"]
mod texture_mode_dialog;
use texture_mode_dialog::{key, mode};

#[path = "egui_selection_dialog_contract/dialog_file_root.rs"]
mod dialog_file_root;
use dialog_file_root::frame_width;

#[path = "egui_selection_dialog_contract/cancel_dialog_file.rs"]
mod cancel_dialog_file;

#[path = "egui_selection_dialog_contract/search_mode_presentation_is.rs"]
mod search_mode_presentation_is;

#[path = "egui_selection_dialog_contract/full_root_modal_open.rs"]
mod full_root_modal_open;
