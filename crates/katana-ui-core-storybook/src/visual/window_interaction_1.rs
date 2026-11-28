pub(super) fn apply_scroll(
    window: &impl StorybookWindowInput,
    state: &mut StorybookWindowState,
) -> bool {
    let Some((delta_x, delta_y)) = window.scroll_wheel() else {
        return false;
    };
    if delta_x == 0.0 && delta_y == 0.0 {
        return false;
    }
    let Some((x, y)) = window.mouse_position() else {
        return apply_scroll_delta(state, delta_y);
    };
    let Some(point) = normalize_mouse_point(window, x, y) else {
        return false;
    };
    let vertical_changed = apply_scroll_delta_at(state, point.x, point.y, delta_y);
    let horizontal_changed = apply_scroll_delta_x_at(state, point.x, point.y, delta_x);
    vertical_changed || horizontal_changed
}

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

pub(super) fn apply_mouse_click(
    window: &impl StorybookWindowInput,
    state: &mut StorybookWindowState,
    frame: &Canvas,
    left_mouse_was_down: &mut bool,
    right_mouse_was_down: &mut bool,
) -> bool {
    let left_started = click_started(window, MouseButton::Left, left_mouse_was_down);
    let right_started = click_started(window, MouseButton::Right, right_mouse_was_down);
    if release_mouse_interactions(window, state) {
        return true;
    }
    let Some((mouse_x, mouse_y)) = window.mouse_position() else {
        return false;
    };
    let Some(point) = normalize_mouse_point(window, mouse_x, mouse_y) else {
        return false;
    };
    let x = point.x;
    let raw_y = point.y;
    if apply_active_mouse_drag(
        state,
        frame,
        left_started,
        window.mouse_down(MouseButton::Left),
        x,
        raw_y,
    ) {
        return true;
    }
    if window.mouse_down(MouseButton::Left)
        && let Some(target) = state.drag_scroll_target
    {
        return apply_scrollbar_drag_target(state, target, x, raw_y);
    }
    let y = click_content_y(state, x, raw_y);
    if window.mouse_down(MouseButton::Left) && state.tabs_drag_target.is_some() {
        return tabs_drag::apply_drag_at(state, x, y);
    }
    if window.mouse_down(MouseButton::Left) && state.text_area_resize_dragging {
        return text_area_resize::apply_drag_at(state, x, y);
    }
    apply_started_mouse_click(state, x, raw_y, y, left_started, right_started)
}

fn release_mouse_interactions(
    window: &impl StorybookWindowInput,
    state: &mut StorybookWindowState,
) -> bool {
    if window.mouse_down(MouseButton::Left) {
        return false;
    }
    state.drag_scroll_target = None;
    state.text_area_resize_dragging = false;
    clear_pending_text_selection(state);
    tabs_drag::release(state) || state.screen_state.release_button_press()
}

fn apply_active_mouse_drag(
    state: &mut StorybookWindowState,
    frame: &Canvas,
    left_started: bool,
    mouse_down: bool,
    x: usize,
    raw_y: usize,
) -> bool {
    if apply_text_selection(state, frame, left_started, mouse_down, x, raw_y) {
        return true;
    }
    if mouse_down && let Some(target) = state.drag_scroll_target {
        return apply_scrollbar_drag_target(state, target, x, raw_y);
    }
    false
}

fn apply_started_mouse_click(
    state: &mut StorybookWindowState,
    x: usize,
    raw_y: usize,
    y: usize,
    left_started: bool,
    right_started: bool,
) -> bool {
    if !left_started && !right_started {
        return false;
    }
    if left_started
        && let Some(region) = panel_scroll_drag::vertical_region_at(
            x,
            raw_y,
            state.panel_scroll,
            state.selected_page,
            state.tree_expansion,
            state.scrollbar_visible,
        )
    {
        state.drag_scroll_target = Some(PanelScrollDragTarget::Vertical(region));
        return apply_scrollbar_drag(state, region, raw_y);
    }
    if left_started && text_area_resize::handle_at(state, x, y) {
        state.text_area_resize_dragging = true;
        return text_area_resize::apply_drag_at(state, x, y);
    }
    if left_started && tabs_drag::start_at(state, x, y) {
        return true;
    }
    if right_started {
        return context_click::apply_context_click(state, x, y);
    }
    apply_click(state, x, y)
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

fn clear_pending_text_selection(state: &mut StorybookWindowState) {
    if state.text_selection_start.is_some() && state.text_selection_end.is_none() {
        state.text_selection_start = None;
    }
}

fn display_text_selection_enabled(page: &str) -> bool {
    page == "text"
}

fn register_text_selection_change(state: &mut StorybookWindowState) {
    state.screen_state.action_count += 1;
    state.screen_state.last_action = "select_text";
    state.screen_state.last_event = "text_selection_changed";
    state.screen_state.state_label = "selection=active";
}

fn text_run_contains_point(frame: &Canvas, x: usize, y: usize) -> bool {
    frame.text_runs().iter().any(|run| {
        let rect = run.rect();
        x >= rect.x && x <= rect.right() && y >= rect.y && y <= rect.bottom()
    })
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
