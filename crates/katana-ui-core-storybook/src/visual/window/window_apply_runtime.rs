use super::{
    Canvas, StorybookRuntimeWindow, StorybookWindowState, apply_hover, apply_keyboard,
    apply_mouse_click, apply_scroll, present_for_window, render, render_frame_for_window_scale,
    show_active_text_caret, update_active_text_caret, window_mouse_trace,
};

pub(super) fn run_single_window<W: StorybookRuntimeWindow>(
    window: &mut W,
    renderer: &mut render::StorybookFrameRenderer,
    mut frame: Canvas,
    frames: usize,
    mut state: StorybookWindowState,
) -> Result<(), W::Error> {
    let mut frame_index = 0;
    let mut left_mouse_was_down = false;
    let mut right_mouse_was_down = false;
    let mut text_caret_epoch_frame = 0;
    let mut presented = present_for_window(window, &frame);
    let mut presented_window_size = window.surface_size();
    while frames == 0 || frame_index < frames {
        if !StorybookRuntimeWindow::is_open(window) {
            break;
        }
        window_mouse_trace::record(window, &state, frame_index);
        let scrolled = apply_scroll(window, &mut state);
        let hovered = apply_hover(window, &mut state);
        let clicked = apply_mouse_click(
            window,
            &mut state,
            &frame,
            &mut left_mouse_was_down,
            &mut right_mouse_was_down,
        );
        let keyed = apply_keyboard(window, &mut state, &frame);
        if clicked || keyed {
            text_caret_epoch_frame = frame_index;
            show_active_text_caret(&mut state);
        }
        let runtime_tick = apply_runtime_tick_for_frame(&mut state, clicked || keyed);
        let caret_changed =
            update_active_text_caret(&mut state, frame_index, text_caret_epoch_frame);
        let frame_changed =
            scrolled || hovered || clicked || keyed || runtime_tick || caret_changed;
        if frame_changed {
            frame = render_frame_for_window_scale(renderer, &state);
        }
        let window_size = window.surface_size();
        if frame_changed || window_size != presented_window_size {
            presented = present_for_window(window, &frame);
            presented_window_size = window_size;
        }
        window.update_frame(&presented)?;
        window.wait_for_next_frame();
        frame_index += 1;
    }
    Ok(())
}

pub(super) fn window_state_for_selected_page_and_preset(
    selected_page: &'static str,
    preset_index: Option<usize>,
) -> StorybookWindowState {
    StorybookWindowState {
        selected_page,
        preset_index: preset_index.unwrap_or_default(),
        ..StorybookWindowState::default()
    }
}

pub(super) fn apply_runtime_tick(state: &mut StorybookWindowState) -> bool {
    if state.selected_page != "progress-bar" {
        return false;
    }
    let before = state.screen_state.progress_percent();
    state
        .screen_state
        .register_progress_bar_timed_tick(render::FRAME_DELAY_MS as u16);
    state.screen_state.progress_percent() != before
}

pub(super) fn apply_runtime_tick_for_frame(
    state: &mut StorybookWindowState,
    user_activation_changed: bool,
) -> bool {
    if user_activation_changed {
        return false;
    }
    apply_runtime_tick(state)
}

pub(super) fn clear_hover(state: &mut StorybookWindowState) -> bool {
    super::super::window_frame::clear_hover(state)
}

pub(in crate::visual) fn clear_hover_for_audit(state: &mut StorybookWindowState) -> bool {
    clear_hover(state)
}
