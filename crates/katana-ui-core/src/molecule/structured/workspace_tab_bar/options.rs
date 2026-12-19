use super::identifiers::{WorkspaceTabGroupId, WorkspaceTabId};

use crate::render_model::UiIconProps;

use serde::{Deserialize, Serialize};

const DEFAULT_OVERFLOW_TRIGGER_WIDTH: u16 = 44;

const DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS: u16 = 500;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceTabTone {
    #[default]
    Default,
    Accent,
    Warning,
    Danger,
    Muted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceTabClosePresentation {
    pub visible_label: String,
    pub tooltip: String,
    pub accessibility_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceTab {
    pub id: WorkspaceTabId,
    pub title: String,
    pub icon: Option<UiIconProps>,
    pub dirty: bool,
    pub pinned: bool,
    pub closeable: bool,
    pub groupable: bool,
    pub tone: WorkspaceTabTone,
    pub tooltip: Option<String>,
    pub group_id: Option<WorkspaceTabGroupId>,
    pub accessibility_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close_presentation: Option<Box<WorkspaceTabClosePresentation>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceTabGroup {
    pub id: WorkspaceTabGroupId,
    pub label: String,
    pub color: String,
    #[serde(default)]
    pub parent_group_id: Option<WorkspaceTabGroupId>,
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceTabBarOptions {
    pub tabs: Vec<WorkspaceTab>,
    pub groups: Vec<WorkspaceTabGroup>,
    pub overflow_trigger_width: u16,
    pub collapsed_group_auto_expand_ms: u16,
}

#[path = "options/tab_workspace.rs"]
mod tab_workspace;
