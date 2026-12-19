use super::UiNodeId;

use serde::{Deserialize, Serialize};

pub const UI_LINK_OPEN_ACTION_ID: &str = "ui.link.open";

pub const UI_DISCLOSURE_TOGGLE_ACTION_ID: &str = "ui.disclosure.toggle";

pub const UI_IMAGE_HIGHLIGHT_ACTION_ID: &str = "ui.image.highlight";

pub const UI_CODE_COPY_ACTION_ID: &str = "ui.code.copy";

pub const UI_TASK_TOGGLE_ACTION_ID: &str = "ui.task.toggle";

pub const UI_TASK_SET_STATE_ACTION_ID: &str = "ui.task.set_state";

pub const UI_TASK_STATE_ID_PREFIX: &str = "ui-task-state:";

pub const UI_SETTINGS_FIELD_ACTIVATE_ACTION_ID: &str = "ui.settings.field.activate";

pub const UI_SETTINGS_SECTION_TOGGLE_ACTION_ID: &str = "ui.settings.section.toggle";

pub const UI_TREE_ROW_ACTION_ID: &str = "ui.tree.row";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiHostActionKind {
    Command,
    Navigation,
    Disclosure,
    SurfaceControl,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiHostActionSpec {
    pub action_id: String,
    pub label: String,
    pub kind: UiHostActionKind,
    pub enabled: bool,
    pub payload: String,
    #[serde(default)]
    pub typed_payload: UiHostActionPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UiHostActionPayload {
    #[default]
    None,
    SurfaceControl(UiSurfaceControlActionPayload),
    TaskControl(UiTaskControlActionPayload),
    TaskControlState(UiTaskControlStateActionPayload),
    SettingsFieldControl(UiSettingsFieldControlActionPayload),
    SettingsSectionToggle(UiSettingsSectionToggleActionPayload),
    TreeRow(UiTreeRowActionPayload),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiTreeRowActionKind {
    Select,
    Toggle,
    Focus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiTreeRowActionPayload {
    pub node_id: String,
    pub action_kind: UiTreeRowActionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSurfaceControlActionPayload {
    pub node_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiTaskControlActionPayload {
    pub node_id: String,
    pub row_index: usize,
    pub state_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiTaskControlStateActionPayload {
    pub node_id: String,
    pub row_index: usize,
    pub state_id: String,
    pub marker: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettingsFieldControlActionPayload {
    pub field_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettingsSectionToggleActionPayload {
    pub section_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiHostActionPlan {
    pub target: UiNodeId,
    pub action_id: String,
    pub label: String,
    pub kind: UiHostActionKind,
    pub enabled: bool,
    pub payload: String,
    #[serde(default)]
    pub typed_payload: UiHostActionPayload,
}

#[path = "host_action_types/action_ui_payload.rs"]
mod action_ui_payload;

#[path = "host_action_types/control_payload_settings.rs"]
mod control_payload_settings;
