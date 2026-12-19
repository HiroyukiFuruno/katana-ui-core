mod action_bridge;

mod host_action_bridge;

use crate::event::UiEvent;

use crate::event::drag::{DRAG_CANCEL_REASON_KEYBOARD_ESCAPE, DragEvent};

use crate::interaction::drag_and_drop::{
    DragData, DropEffect, OS_FILE_LIST_TAG, OS_TEXT_TAG, OS_URL_TAG,
};

use crate::molecule::selection::window_control_button_group::{
    WindowControlButtonGroupEvent, WindowControlKind,
};

use crate::render_model::{RenderContext, UiNodeId, UiTree};

use crate::window::{WindowCommand, WindowId};

use serde::{Deserialize, Serialize};

pub use action_bridge::AdapterActionBridge;

pub use host_action_bridge::AdapterHostActionBridge;

pub trait WidgetAdapter {
    type Output;

    fn render_tree(&self, tree: &UiTree, context: &RenderContext) -> Self::Output;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventSink {
    events: Vec<UiEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostHandle {
    id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdapterExtension {
    PlatformMenu(PlatformMenuRequest),
    Ime(ImeRequest),
    DragDrop(DragDropRequest),
    WindowControl(WindowControlDispatchRequest),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformMenuRequest {
    pub menu_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImeRequest {
    pub target: UiNodeId,
    pub input_kind: ImeInputKind,
    pub phase: ImeRequestPhase,
    pub preedit: String,
    pub commit_text: String,
    pub caret: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImeInputKind {
    SingleLine,
    Multiline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImeRequestPhase {
    Start,
    Update,
    Commit,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DragDropRequest {
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowControlDispatchRequest {
    pub window_id: WindowId,
    pub control: WindowControlKind,
}

pub const NATIVE_DND_ESCAPE_HATCH_TAGS: [&str; 3] = [OS_FILE_LIST_TAG, OS_URL_TAG, OS_TEXT_TAG];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeDragDropBridge;

#[path = "adapter_contract_model/event_sink_request.rs"]
mod event_sink_request;
