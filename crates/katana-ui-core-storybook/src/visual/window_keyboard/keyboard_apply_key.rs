use super::{
    Canvas, FOCUS_OFFSET, Key, KeyRepeat, RuntimeKeyboardInput, StorybookKeyboardInput,
    StorybookKeyboardRuntimeReport, StorybookWindowState, Window,
    apply_clickable_keyboard_activation_for_audit, apply_clipboard_paste_text,
    apply_tabs_keyboard_shortcut, apply_text_area_key, apply_text_input_key,
    copy_selected_text_to_clipboard_for_frame, focus_clickable_at_for_audit,
    focus_component_specific_clickable, focus_navigation_clickable, preview_detail,
    read_clipboard_text, tabs_keyboard_shortcut, text_area_key, text_input_key,
};

impl StorybookKeyboardInput for Window {
    fn key_down(&self, key: Key) -> bool {
        self.is_key_down(key)
    }

    fn keys_pressed(&self) -> Vec<Key> {
        self.get_keys_pressed(KeyRepeat::Yes)
    }
}

pub(in super::super) fn apply_keyboard(
    window: &dyn StorybookKeyboardInput,
    state: &mut StorybookWindowState,
    frame: &Canvas,
) -> bool {
    let shifted = window.key_down(Key::LeftShift) || window.key_down(Key::RightShift);
    let command_or_control = window.key_down(Key::LeftCtrl)
        || window.key_down(Key::RightCtrl)
        || window.key_down(Key::LeftSuper)
        || window.key_down(Key::RightSuper);
    let mut changed = false;
    for key in window.keys_pressed() {
        changed |= apply_keyboard_key(key, command_or_control, shifted, state, frame);
    }
    changed
}

impl StorybookKeyboardInput for RuntimeKeyboardInput {
    fn key_down(&self, _key: Key) -> bool {
        false
    }

    fn keys_pressed(&self) -> Vec<Key> {
        vec![self.pressed]
    }
}

pub(in super::super) fn runtime_report() -> StorybookKeyboardRuntimeReport {
    let frame = Canvas::new(1, 1, 0);
    let mut checkbox = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let checkbox_focused = apply_keyboard_key(Key::Tab, false, false, &mut checkbox, &frame);
    let checkbox_toggled = apply_keyboard(
        &RuntimeKeyboardInput {
            pressed: Key::Space,
        },
        &mut checkbox,
        &frame,
    );

    let mut modal = StorybookWindowState {
        selected_page: "modal",
        ..StorybookWindowState::default()
    };
    let _ = apply_keyboard_key(Key::Tab, false, false, &mut modal, &frame);
    let modal_closed = apply_keyboard_key(Key::Escape, false, false, &mut modal, &frame);

    let unhandled_key_ignored = !apply_keyboard(
        &RuntimeKeyboardInput { pressed: Key::F12 },
        &mut checkbox,
        &frame,
    );
    let unavailable_clipboard_ignored =
        unhandled_key_ignored && !apply_keyboard_key(Key::V, true, false, &mut checkbox, &frame);

    StorybookKeyboardRuntimeReport {
        checkbox_focused,
        checkbox_toggled,
        modal_closed,
        unavailable_clipboard_ignored,
    }
}

pub(super) fn apply_keyboard_key(
    key: Key,
    command_or_control: bool,
    shifted: bool,
    state: &mut StorybookWindowState,
    frame: &Canvas,
) -> bool {
    let mut clipboard_text = read_clipboard_text;
    apply_keyboard_key_with_clipboard(
        key,
        command_or_control,
        shifted,
        state,
        frame,
        &mut clipboard_text,
    )
}

pub(super) fn apply_keyboard_key_with_clipboard(
    key: Key,
    command_or_control: bool,
    shifted: bool,
    state: &mut StorybookWindowState,
    frame: &Canvas,
    clipboard_text: &mut dyn FnMut() -> Option<String>,
) -> bool {
    if let Some(shortcut) = tabs_keyboard_shortcut(key, command_or_control, shifted)
        && apply_tabs_keyboard_shortcut(state, shortcut)
    {
        return true;
    }
    if command_or_control {
        if key == Key::C && copy_selected_text_to_clipboard_for_frame(state, frame) {
            return true;
        }
        if key == Key::V
            && let Some(text) = clipboard_text()
            && apply_clipboard_paste_text(state, text.as_str())
        {
            return true;
        }
        return false;
    }
    if key == Key::Tab {
        return focus_default_clickable(state);
    }
    if state.selected_page == "text-area"
        && let Some(input) = text_area_key(key, shifted)
        && apply_text_area_key(state, input)
    {
        return true;
    }
    if let Some(input) = text_input_key(key, shifted)
        && apply_text_input_key(state, input)
    {
        return true;
    }
    if is_clickable_keyboard_activation_key(key) {
        return apply_clickable_keyboard_activation_for_audit(state);
    }
    false
}

pub(super) fn focus_default_clickable(state: &mut StorybookWindowState) -> bool {
    if let Some(focused) = focus_component_specific_clickable(state) {
        return focused;
    }
    if let Some(focused) = focus_navigation_clickable(state) {
        return focused;
    }
    let target = preview_detail::component_action_hit_rect(state.selected_page);
    focus_clickable_at_for_audit(state, target.x + FOCUS_OFFSET, target.y + FOCUS_OFFSET)
}

pub(super) fn is_clickable_keyboard_activation_key(key: Key) -> bool {
    matches!(
        key,
        Key::Space | Key::Enter | Key::NumPadEnter | Key::Escape
    )
}
