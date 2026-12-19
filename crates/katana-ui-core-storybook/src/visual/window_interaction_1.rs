pub(in crate::visual) fn component_instance_id_for_page(
    page: &str,
    instance_id: &'static str,
) -> &'static str {
    if instance_id != DEFAULT_INSTANCE_ID {
        return instance_id;
    }
    match page {
        "text-input" => DEFAULT_TEXT_INPUT_INSTANCE,
        "text-area" => DEFAULT_TEXT_AREA_INSTANCE,
        _ => instance_id,
    }
}

pub(super) fn copy_selected_text_to_clipboard_for_frame(
    state: &mut StorybookWindowState,
    frame: &Canvas,
) -> bool {
    let Some(start) = state.text_selection_start else {
        return false;
    };
    let Some(end) = state.text_selection_end else {
        return false;
    };
    let payload = copy_payload_for_selection(frame.text_runs(), TextSelection::drag(start, end));
    if payload.is_empty() {
        return false;
    }
    state.clipboard_text = payload.clone();
    state.screen_state.action_count += 1;
    state.screen_state.last_action = "copy_selection";
    state.screen_state.last_event = "clipboard_copy";
    state.screen_state.state_label = "clipboard=selected_text";
    write_clipboard_payload(&payload, clipboard_writer());
    true
}

type ClipboardWriter = fn(&str) -> Result<(), std::io::Error>;

#[cfg(not(test))]
fn clipboard_writer() -> Option<ClipboardWriter> {
    Some(write_clipboard_text)
}

#[cfg(test)]
fn clipboard_writer() -> Option<ClipboardWriter> {
    None
}

fn write_clipboard_payload(payload: &str, writer: Option<ClipboardWriter>) {
    if let Some(writer) = writer
        && let Err(error) = writer(payload)
    {
        eprintln!("[katana-ui-core-storybook] clipboard write failed: {error}");
    }
}

fn apply_text_selection(
    state: &mut StorybookWindowState,
    frame: &Canvas,
    left_started: bool,
    left_down: bool,
    x: usize,
    y: usize,
) -> bool {
    if !display_text_selection_enabled(state.selected_page) {
        return false;
    }
    if !left_down {
        return false;
    }
    if left_started && text_run_contains_point(frame, x, y) {
        state.text_selection_start = Some((x, y));
        state.text_selection_end = None;
        return true;
    }
    if let Some(start) = state.text_selection_start {
        let selection = TextSelection::drag(start, (x, y));
        if selected_text_run_rects(frame.text_runs(), selection).is_empty() {
            state.text_selection_end = None;
            return false;
        }
        state.text_selection_end = Some((x, y));
        register_text_selection_change(state);
        return true;
    }
    false
}

pub(super) fn apply_text_selection_drag_for_audit(
    state: &mut StorybookWindowState,
    frame: &Canvas,
    start: (usize, usize),
    end: (usize, usize),
) -> bool {
    let started = apply_text_selection(state, frame, true, true, start.0, start.1);
    let dragged = apply_text_selection(state, frame, false, true, end.0, end.1);
    started && dragged
}

#[cfg(test)]
pub(super) fn apply_text_selection_press_for_test(
    state: &mut StorybookWindowState,
    frame: &Canvas,
    x: usize,
    y: usize,
) -> bool {
    apply_text_selection(state, frame, true, true, x, y)
}

pub(super) fn apply_text_copy_shortcut_for_audit(
    state: &mut StorybookWindowState,
    frame: &Canvas,
) -> bool {
    copy_selected_text_to_clipboard_for_frame(state, frame)
}

pub(super) fn apply_text_paste_shortcut_for_audit(state: &mut StorybookWindowState) -> bool {
    let text = state.clipboard_text.clone();
    if text.is_empty() {
        return false;
    }
    apply_clipboard_paste_text(state, text.as_str())
}

#[path = "window_interaction_1/apply_mouse_text.rs"]
mod apply_mouse_text;
pub(super) use apply_mouse_text::{apply_mouse_click, apply_scroll};
use apply_mouse_text::{
    display_text_selection_enabled, register_text_selection_change, text_run_contains_point,
};
