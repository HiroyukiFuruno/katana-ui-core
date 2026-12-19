use super::CommandChromeDropdown;

use crate::molecule::toolbar::{
    KeyCombo, SplitAction, ToolbarAction, ToolbarActionId, ToolbarGroupId, ToolbarPriority,
};

use crate::render_model::UiIconProps;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandChromeDisplayMode {
    IconOnly,
    #[default]
    IconLeading,
    IconTrailing,
    LabelOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromeAction {
    id: ToolbarActionId,
    label: String,
    icon: Option<UiIconProps>,
    tooltip: Option<String>,
    accessibility_label: Option<String>,
    disabled: bool,
    priority: ToolbarPriority,
    accelerator: Option<KeyCombo>,
    group_id: Option<ToolbarGroupId>,
    split: Option<SplitAction>,
    dropdown: Option<CommandChromeDropdown>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromeMeasuredAction {
    action_id: ToolbarActionId,
    width: u32,
}

impl CommandChromeMeasuredAction {
    #[must_use]
    pub fn new(action_id: impl Into<ToolbarActionId>, width: u32) -> Self {
        Self {
            action_id: action_id.into(),
            width,
        }
    }

    #[must_use]
    pub(crate) const fn action_id(&self) -> &ToolbarActionId {
        &self.action_id
    }

    #[must_use]
    pub(crate) const fn width(&self) -> u32 {
        self.width
    }
}

impl Clone for CommandChromeMeasuredAction {
    fn clone(&self) -> Self {
        Self::new(self.action_id.clone(), self.width)
    }
}

#[path = "action/model_label_icon.rs"]
mod model_label_icon;
