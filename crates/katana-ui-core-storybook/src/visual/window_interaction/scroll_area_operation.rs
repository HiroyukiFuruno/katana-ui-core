use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::layout::{ScrollArea, ScrollAxis};

use katana_ui_core::render_model::{UiScrollbarVisibility, UiStateId};

use super::StorybookWindowState;

use crate::visual::{dedicated_dod_layout_scroll_area, preview_detail};

const STATE_ID: &str = "scroll-area.storybook";

const VIEWPORT_WIDTH: u32 = 120;

const VIEWPORT_HEIGHT: u32 = 72;

const CONTENT_WIDTH: u32 = 220;

const CONTENT_HEIGHT: u32 = 180;

const WHEEL_DY: i32 = 48;

const DRAG_DY: i32 = 72;

const KEYBOARD_DY: i32 = 36;

const RESIZE_VIEWPORT_HEIGHT: u32 = 48;

const EDGE_THRESHOLD: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) enum ScrollAreaStoryAction {
    Scroll,
    Drag,
    Focus,
    Hover,
    Keyboard,
    Resize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::visual) struct ScrollAreaStoryState {
    offset_x: u32,
    offset_y: u32,
    focused: bool,
    hovered: bool,
    dragging: bool,
    resized: bool,
    callback: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct ScrollAreaStoryUpdate {
    pub(in crate::visual) action: &'static str,
    pub(in crate::visual) event: &'static str,
    pub(in crate::visual) state: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_requires_focus_and_scroll_clamps_at_the_content_boundary() {
        let mut state = ScrollAreaStoryState::default();

        let ignored = state.apply_action(ScrollAreaStoryAction::Keyboard);
        assert_eq!("scroll_area_keyboard_without_focus", ignored.action);
        assert_eq!("focused=false", ignored.state);

        for _ in 0..4 {
            let _ = state.apply_action(ScrollAreaStoryAction::Scroll);
        }
        assert_eq!("callback=scroll_area", state.callback());
        assert_eq!(CONTENT_HEIGHT - VIEWPORT_HEIGHT, state.offset_y());
    }
}

#[path = "scroll_area_operation/area_scroll_state.rs"]
mod area_scroll_state;
pub(super) use area_scroll_state::operation_at;
