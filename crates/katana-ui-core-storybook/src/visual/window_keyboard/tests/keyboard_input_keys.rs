use super::*;

impl StorybookKeyboardInput for FakeKeyboard {
    fn key_down(&self, key: Key) -> bool {
        self.down.contains(&key)
    }

    fn keys_pressed(&self) -> Vec<Key> {
        self.pressed.clone()
    }
}

#[test]
fn headless_keyboard_runtime_report_passes() {
    assert!(runtime_report().passed());
}

#[test]
fn keyboard_input_port_routes_pressed_keys_and_modifiers() {
    let keyboard = FakeKeyboard {
        down: vec![Key::LeftShift],
        pressed: vec![Key::Tab, Key::Space],
    };
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };

    assert!(apply_keyboard(&keyboard, &mut state, &Canvas::new(1, 1, 0)));
    assert!(state.screen_state.is_checkbox_checked_at(0));
}

#[test]
fn command_copy_and_injected_paste_route_through_keyboard_contract() {
    let mut frame = Canvas::new(100, 40, 0);
    frame.record_text_run("selected", 0, 0, 80, 20);
    let mut state = StorybookWindowState {
        selected_page: "text",
        text_selection_start: Some((0, 0)),
        text_selection_end: Some((80, 20)),
        ..StorybookWindowState::default()
    };
    assert!(apply_keyboard_key_with_clipboard(
        Key::C,
        true,
        false,
        &mut state,
        &frame,
        &mut || None
    ));
    assert_eq!("selected", state.clipboard_text);

    state.selected_page = "text-input";
    let instance = crate::visual::window_interaction::component_instance_id_for_page(
        state.selected_page,
        state.selected_instance_id,
    );
    state
        .screen_state
        .register_text_input_focus_for(instance, "", false);
    assert!(apply_keyboard_key_with_clipboard(
        Key::V,
        true,
        false,
        &mut state,
        &frame,
        &mut || Some("pasted".to_string())
    ));
    assert!(state.screen_state.text_input_value().contains("pasted"));
}

#[test]
fn keyboard_key_routes_text_area_text_input_tabs_and_unhandled_keys() {
    let frame = Canvas::new(1, 1, 0);
    for page in ["text-area", "text-input", "tabs"] {
        let mut state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };
        if page == "tabs" {
            assert!(apply_keyboard_key(
                Key::Tab,
                false,
                false,
                &mut state,
                &frame
            ));
        } else {
            let instance = crate::visual::window_interaction::component_instance_id_for_page(
                state.selected_page,
                state.selected_instance_id,
            );
            if page == "text-area" {
                state
                    .screen_state
                    .register_text_area_focus_for(instance, false, false);
            } else {
                state
                    .screen_state
                    .register_text_input_focus_for(instance, "", false);
            }
            assert!(apply_keyboard_key(Key::A, false, false, &mut state, &frame));
        }
    }

    let mut state = StorybookWindowState::default();
    assert!(!apply_keyboard_key(
        Key::F12,
        false,
        false,
        &mut state,
        &frame
    ));
    assert!(!apply_keyboard_key_with_clipboard(
        Key::V,
        true,
        false,
        &mut state,
        &frame,
        &mut || None
    ));
}

#[test]
fn focused_checkbox_space_uses_native_keyboard_activation_path() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let frame = Canvas::new(1, 1, 0);

    assert!(apply_keyboard_key(
        Key::Tab,
        false,
        false,
        &mut state,
        &frame
    ));

    assert!(apply_keyboard_key(
        Key::Space,
        false,
        false,
        &mut state,
        &frame
    ));

    assert_eq!("checkbox_keyboard_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=true", state.screen_state.state_label);
    assert!(state.screen_state.is_checkbox_checked_at(0));
}
