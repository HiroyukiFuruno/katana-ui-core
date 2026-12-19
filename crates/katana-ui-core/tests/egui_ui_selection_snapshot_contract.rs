#![cfg(feature = "egui")]

use katana_ui_core::atom::{TextArea, TextAreaEvent};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory, KucOrderedHistoryPort,
    KucOrderedHistoryPortError, KucOrderedHistoryRequest, KucOrderedHistoryResponse,
    KucRootEventBatchContext, KucUiSelectionAvailability, KucUiSelectionPhase,
    KucUiSelectionRestoreError, KucUiSelectionSnapshot, TextCommandSurfaceStyle,
};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfaceHistoryOperation, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::{cell::RefCell, rc::Rc};

type Events = Rc<RefCell<Vec<TextSurfaceEvent>>>;

struct BoundaryHistoryPort {
    response: Option<KucOrderedHistoryResponse>,
    deliveries: Rc<RefCell<Vec<BoundaryDelivery>>>,
}

struct BoundaryDelivery {
    operation: TextSurfaceHistoryOperation,
    events: Vec<TextSurfaceEvent>,
    selection: KucUiSelectionSnapshot,
}

#[path = "egui_ui_selection_snapshot_contract/history_input_selection.rs"]
mod history_input_selection;

#[path = "egui_ui_selection_snapshot_contract/root.rs"]
mod root;

#[path = "egui_ui_selection_snapshot_contract/snapshot.rs"]
mod snapshot;

#[path = "egui_ui_selection_snapshot_contract/frame_input.rs"]
mod frame_input;
use frame_input::{assert_ordered_history_input, frame, frame_with_events};

#[path = "egui_ui_selection_snapshot_contract/discard_selection.rs"]
mod discard_selection;
use discard_selection::{fixture, selection_lease};
