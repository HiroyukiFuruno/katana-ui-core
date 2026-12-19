use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiActionResult};

use katana_ui_core::molecule::{ChoiceItem, SideMenu};

const SIDE_MENU_ITEM_COUNT: usize = 5;

const EXTENSIONS_SIDE_MENU_INDEX: usize = 3;

const LAST_SIDE_MENU_INDEX: usize = 4;

const MAX_SIDE_MENU_SCROLL_OFFSET: usize = 3;

const SIDE_MENU_SCROLL_DELTA_Y: i32 = 48;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct SideMenuScreenState {
    pub(super) selected_index: Option<usize>,
    pub(super) focus_index: Option<usize>,
    pub(super) hovered: bool,
    pub(super) scroll_offset: usize,
    pub(super) hover_expansion: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SideMenuScreenAction {
    Select(usize),
    Focus,
    Hover,
    KeyboardNext,
    Scroll,
    HoverExpansion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SideMenuScreenUpdate {
    pub(super) action: &'static str,
    pub(super) event: &'static str,
    pub(super) state: &'static str,
}

#[cfg(test)]
#[path = "screen_state_side_menu/tests.rs"]
mod tests;

#[path = "screen_state_side_menu/state_label.rs"]
mod state_label;

#[path = "screen_state_side_menu/apply_core_menu.rs"]
mod apply_core_menu;
