use super::canvas::Canvas;
use super::text_selection::{TextSelection, copy_payload_for_selection, selected_text_run_rects};
use minifb::{MouseButton, MouseMode, Window};

mod button_operation;
mod clickable_operation;
pub(super) mod collapsible_panel_state;
pub(super) mod color_picker_operation;
pub(super) mod color_picker_state;
pub(super) mod color_picker_update;
pub(super) mod command_palette_state;
mod content_position;
mod context_click;
#[cfg(test)]
mod coverage_edge_tests;
mod cursor_operation;
pub(super) mod diagnostics_list_event_assertions;
pub(super) mod diagnostics_list_fixture;
pub(super) mod diagnostics_list_operation;
pub(super) mod diagnostics_list_option_state;
pub(super) mod diagnostics_list_state;
pub(super) mod diagnostics_list_update;
mod drag_and_drop_contract;
pub(super) mod drag_and_drop_operation;
pub(super) mod dynamic_array_editor_operation;
pub(super) mod layout_operation;
mod panel_scroll_drag;
mod panel_scroll_state_store;
mod preset_selection;
pub(super) mod runtime_structured_state;
pub(super) mod scroll_area_operation;
mod scroll_operation;
pub(super) mod settings_list_operation;
pub(super) mod settings_list_state;
pub(super) mod settings_list_update;
pub(super) mod shortcut_cheatsheet_fixture;
pub(super) mod shortcut_cheatsheet_state;
pub(super) mod split_pane_operation;
mod state_store;
#[cfg(test)]
mod state_store_tests;
mod tabs_drag;
mod tabs_focus;
mod tabs_keyboard;
mod text_area_keyboard;
mod text_area_resize;
mod text_input_keyboard;
pub(super) mod theme_tokens_operation;
pub(super) mod virtualization_state;

use super::dedicated_context_menu_popup;
use super::navigation_tree::{NavigationRow, TreeExpansionState, row_from_click};
use super::panel_scroll_state::PanelScrollOffsets;
use super::preview_detail;
use super::render::{HEIGHT, WIDTH};
use super::screen_state::StorybookScreenState;
use super::text_area_screen_state::DEFAULT_TEXT_AREA_INSTANCE;
use super::text_input_screen_state::DEFAULT_TEXT_INPUT_INSTANCE;
use super::window_coordinates::{
    CanvasPoint, SurfaceSize, WindowPoint, window_point_to_canvas_point,
};
use crate::DEFAULT_STORYBOOK_PAGE;
pub(super) use button_operation::apply_hover_at;
use button_operation::button_operation_at;
pub(super) use content_position::click_content_y;
pub(super) use cursor_operation::{StorybookCursorStyle, cursor_style_at};
use panel_scroll_drag::PanelScrollDragTarget;
use panel_scroll_state_store::StorybookPanelScrollStateStore;
#[cfg(test)]
use scroll_operation::apply_horizontal_scrollbar_drag;
use scroll_operation::{
    apply_scroll_delta, apply_scroll_delta_at, apply_scroll_delta_x_at, apply_scrollbar_drag,
    apply_scrollbar_drag_target,
};
pub(in crate::visual) use state_store::DEFAULT_INSTANCE_ID;
use state_store::StorybookScreenStateStore;
use std::collections::BTreeMap;
use tabs_drag::TabsDragTarget;
pub(super) use tabs_keyboard::apply_tabs_keyboard_shortcut;
pub(super) use text_area_keyboard::{TextAreaKey, apply_text_area_key};
pub(super) use text_input_keyboard::{TextInputKey, apply_text_input_key};

const DEFAULT_THEME_ID: &str = "dark";

#[derive(Debug, Clone, PartialEq)]
pub(super) struct StorybookWindowState {
    pub(super) selected_page: &'static str,
    pub(super) theme_id: &'static str,
    pub(super) preset_index: usize,
    pub(super) preset_tab_scroll_x: usize,
    pub(super) selected_instance_id: &'static str,
    pub(super) selected_component_presets: BTreeMap<&'static str, usize>,
    pub(super) selected_component_instances: BTreeMap<&'static str, &'static str>,
    pub(super) scroll_y: usize,
    pub(super) panel_scroll: PanelScrollOffsets,
    pub(super) panel_scroll_states: StorybookPanelScrollStateStore,
    pub(super) scrollbar_visible: bool,
    pub(super) tree_expansion: TreeExpansionState,
    pub(super) show_navigation_lines: bool,
    pub(super) show_navigation_text_connectors: bool,
    pub(super) screen_state: StorybookScreenState,
    pub(super) screen_states: StorybookScreenStateStore,
    pub(super) drag_scroll_target: Option<PanelScrollDragTarget>,
    pub(super) tabs_drag_target: Option<TabsDragTarget>,
    pub(super) text_area_resize_dragging: bool,
    pub(super) text_selection_start: Option<(usize, usize)>,
    pub(super) text_selection_end: Option<(usize, usize)>,
    pub(super) last_hover_signature: Option<(&'static str, usize, usize)>,
    pub(super) clipboard_text: String,
}

impl Default for StorybookWindowState {
    fn default() -> Self {
        Self {
            selected_page: DEFAULT_STORYBOOK_PAGE,
            theme_id: DEFAULT_THEME_ID,
            preset_index: 0,
            preset_tab_scroll_x: 0,
            selected_instance_id: DEFAULT_INSTANCE_ID,
            selected_component_presets: BTreeMap::new(),
            selected_component_instances: BTreeMap::new(),
            scroll_y: 0,
            panel_scroll: PanelScrollOffsets::default(),
            panel_scroll_states: StorybookPanelScrollStateStore::default(),
            scrollbar_visible: true,
            tree_expansion: TreeExpansionState::default(),
            show_navigation_lines: true,
            show_navigation_text_connectors: false,
            screen_state: StorybookScreenState::default(),
            screen_states: StorybookScreenStateStore::default(),
            drag_scroll_target: None,
            tabs_drag_target: None,
            text_area_resize_dragging: false,
            text_selection_start: None,
            text_selection_end: None,
            last_hover_signature: None,
            clipboard_text: String::new(),
        }
    }
}

pub(super) trait StorybookWindowInput {
    fn scroll_wheel(&self) -> Option<(f32, f32)>;
    fn mouse_position(&self) -> Option<(f32, f32)>;
    fn mouse_down(&self, button: MouseButton) -> bool;
    fn surface_size(&self) -> (usize, usize);
}

impl StorybookWindowInput for Window {
    fn scroll_wheel(&self) -> Option<(f32, f32)> {
        self.get_scroll_wheel()
    }

    fn mouse_position(&self) -> Option<(f32, f32)> {
        self.get_unscaled_mouse_pos(MouseMode::Discard)
    }

    fn mouse_down(&self, button: MouseButton) -> bool {
        self.get_mouse_down(button)
    }

    fn surface_size(&self) -> (usize, usize) {
        self.get_size()
    }
}

include!("window_interaction_1.rs");
include!("window_interaction_2.rs");
include!("window_interaction_3.rs");
include!("window_interaction_4.rs");

#[cfg(test)]
mod tests;
