fn normalize_mouse_point(
    window: &impl StorybookWindowInput,
    x: f32,
    y: f32,
) -> Option<CanvasPoint> {
    let (width, height) = window.surface_size();
    window_point_to_canvas_point(
        WindowPoint::new(x, y),
        SurfaceSize::new(width, height),
        SurfaceSize::new(WIDTH, HEIGHT),
    )
}

#[cfg(test)]
pub(super) fn apply_scroll_delta_at_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_y: f32,
) -> bool {
    scroll_operation::apply_scroll_delta_at(state, x, y, delta_y)
}

#[cfg(test)]
pub(super) fn apply_scroll_delta_x_at_for_test(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_x: f32,
) -> bool {
    scroll_operation::apply_scroll_delta_x_at(state, x, y, delta_x)
}

pub(super) fn apply_scroll_delta_x_at_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
    delta_x: f32,
) -> bool {
    scroll_operation::apply_scroll_delta_x_at(state, x, y, delta_x)
}

pub(super) fn focus_clickable_at_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    clickable_operation::focus_at(state, x, y)
}

pub(super) fn apply_command_palette_escape_for_audit(state: &mut StorybookWindowState) -> bool {
    if state.selected_page != "command-palette" {
        return false;
    }
    state.screen_state.register_command_palette_action(
        command_palette_state::CommandPaletteStoryAction::KeyboardClose,
    );
    true
}

pub(super) fn apply_drag_and_drop_drag_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "drag-and-drop" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("drag-and-drop").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_drag_and_drop_action(drag_and_drop_operation::DragAndDropAction::StartPointer);
    true
}

pub(super) fn apply_drag_and_drop_scroll_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "drag-and-drop" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("drag-and-drop").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_drag_and_drop_action(drag_and_drop_operation::DragAndDropAction::ScrollEdge);
    true
}

pub(super) fn apply_drag_and_drop_resize_for_audit(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if state.selected_page != "drag-and-drop" {
        return false;
    }
    if !preview_detail::component_action_hit_rect("drag-and-drop").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_drag_and_drop_action(drag_and_drop_operation::DragAndDropAction::ResizeTarget);
    true
}

#[path = "window_interaction_2/drag_apply_tabs.rs"]
mod drag_apply_tabs;
use drag_apply_tabs::click_started;
#[cfg(all(not(test), target_os = "macos"))]
use drag_apply_tabs::write_clipboard_text;
#[cfg(all(not(test), not(target_os = "macos")))]
use drag_apply_tabs::write_clipboard_text;
pub(super) use drag_apply_tabs::{
    apply_click, apply_clickable_keyboard_activation_for_audit, apply_clipboard_paste_text,
    apply_slide_drag_for_audit, apply_tabs_drag_at_for_audit, release_tabs_drag_for_audit,
    start_tabs_drag_at_for_audit,
};
#[cfg(test)]
pub(super) use drag_apply_tabs::{
    apply_tabs_drag_at_for_test, apply_text_area_resize_drag_at_for_test,
    release_tabs_drag_for_test, start_tabs_drag_at_for_test,
};
