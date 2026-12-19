use super::screen_state_tabs_core::core_event_name;

use super::screen_state_tabs_types::{
    TabsContextMenuCommand, TabsContextMenuState, TabsScreenState, TabsScreenUpdate, tabs_update,
};

use katana_ui_core::render_model::UiNode;

use katana_ui_core::widget::molecules::{
    CloseableTabContextMenu, CloseableTabGroupContextCommand, CloseableTabGroupId,
    ContextMenuAnchor,
};

const RENAMED_GROUP_LABEL: &str = "Reference";

const RECOLORED_GROUP_COLOR: &str = "#5aa65a";

#[cfg(test)]
#[path = "screen_state_tabs_group_context/tests.rs"]
mod tests;

#[path = "screen_state_tabs_group_context/group_context.rs"]
mod group_context;
use group_context::group_move_state;

#[path = "screen_state_tabs_group_context/group_context_move.rs"]
mod group_context_move;
pub(in crate::visual) use group_context_move::group_context_update;
