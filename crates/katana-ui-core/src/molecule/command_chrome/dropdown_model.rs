use crate::interaction::placement::{
    AnchorKind, Placement, PlacementEngine, PlacementRequest, PlacementResult, Rect, Size,
};

use crate::render_model::UiIconProps;

use serde::{Deserialize, Serialize};

const DEFAULT_DROPDOWN_OFFSET: i32 = 4;

const DEFAULT_DROPDOWN_CLAMP_MARGIN: i32 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CommandChromeDropdownItemId(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandChromeDropdownTrigger {
    Primary,
    SplitSecondary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromeDropdownItem {
    id: CommandChromeDropdownItemId,
    label: String,
    accessibility_label: Option<String>,
    tooltip: Option<String>,
    icon: Option<UiIconProps>,
    disabled: bool,
    selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromeDropdown {
    trigger: CommandChromeDropdownTrigger,
    items: Vec<CommandChromeDropdownItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandChromeDropdownLayout {
    trigger_bounds: Rect,
    viewport: Rect,
    panel_size: Size,
}

impl CommandChromeDropdownLayout {
    #[must_use]
    pub const fn new(trigger_bounds: Rect, viewport: Rect, panel_size: Size) -> Self {
        Self {
            trigger_bounds,
            viewport,
            panel_size,
        }
    }

    #[must_use]
    pub const fn trigger_bounds(&self) -> Rect {
        self.trigger_bounds
    }

    #[must_use]
    pub const fn viewport(&self) -> Rect {
        self.viewport
    }

    #[must_use]
    pub const fn panel_size(&self) -> Size {
        self.panel_size
    }

    #[must_use]
    pub(crate) fn resolve(&self) -> PlacementResult {
        PlacementEngine::resolve(
            &PlacementRequest::new(
                AnchorKind::virtual_rect(self.trigger_bounds),
                Placement::BottomStart,
                self.panel_size,
                self.viewport,
            )
            .priority([Placement::BottomStart, Placement::TopStart])
            .offset(DEFAULT_DROPDOWN_OFFSET)
            .clamp_margin(DEFAULT_DROPDOWN_CLAMP_MARGIN),
        )
    }
}

#[cfg(test)]
#[path = "dropdown_model/tests.rs"]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandChromeDropdownCloseReason {
    OutsideClick,
    Escape,
    Explicit,
    ItemActivated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandChromeDropdownKey {
    ArrowUp,
    ArrowDown,
    Home,
    End,
    Enter,
    Space,
    Escape,
}

#[path = "dropdown_model/chrome_command_dropdown.rs"]
mod chrome_command_dropdown;
