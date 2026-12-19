use super::{
    StorybookKeyboardInput, apply_keyboard, apply_keyboard_key, apply_keyboard_key_with_clipboard,
    focus_default_clickable, read_clipboard_text, runtime_report,
};

use crate::visual::canvas::Canvas;

use crate::visual::window_interaction::StorybookWindowState;

use minifb::Key;

struct FakeKeyboard {
    down: Vec<Key>,
    pressed: Vec<Key>,
}

#[test]
fn focused_modal_escape_uses_native_keyboard_close_path() {
    let mut state = StorybookWindowState {
        selected_page: "modal",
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
        Key::Escape,
        false,
        false,
        &mut state,
        &frame
    ));

    assert_eq!("modal_escape", state.screen_state.last_action);
    assert_eq!("modal_closed", state.screen_state.last_event);
    assert_eq!("open=false", state.screen_state.state_label);
}

#[test]
fn closeable_tab_strip_tab_key_focuses_visible_tab_hit_target() {
    let mut state = StorybookWindowState {
        selected_page: "closeable-tab-strip",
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

    assert_eq!("tab_focus", state.screen_state.last_action);
    assert_eq!("closeable_tab_focused", state.screen_state.last_event);
    assert_eq!("tabs.focus=tab", state.screen_state.state_label);
}

#[test]
fn tab_key_focuses_page_specific_clickable_targets() {
    for (page, expected_action, expected_event, expected_state) in [
        ("chip", "chip_focus", "chip_focused", "focused=true"),
        ("menu", "menu_focus", "menu_focused", "focused=true"),
        (
            "context-menu",
            "context_menu_focus",
            "context_menu_focused",
            "focused=true",
        ),
        (
            "breadcrumb",
            "breadcrumb_focus",
            "breadcrumb_focused",
            "route=2",
        ),
        (
            "menu-button",
            "menu_button_focus",
            "menu_button_focused",
            "focused=true",
        ),
        (
            "status-bar",
            "status_bar_segment_focus",
            "focus",
            "focus=branch",
        ),
    ] {
        let mut state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };
        let frame = Canvas::new(1, 1, 0);

        assert!(
            apply_keyboard_key(Key::Tab, false, false, &mut state, &frame),
            "{page} should handle Tab focus"
        );

        assert_eq!(expected_action, state.screen_state.last_action, "{page}");
        assert_eq!(expected_event, state.screen_state.last_event, "{page}");
        assert_eq!(expected_state, state.screen_state.state_label, "{page}");
    }
}

#[test]
fn tabs_shortcut_tooltip_focus_and_test_clipboard_cover_native_boundaries() {
    let frame = Canvas::new(1, 1, 0);
    let mut tabs = StorybookWindowState {
        selected_page: "tabs",
        ..StorybookWindowState::default()
    };
    assert!(apply_keyboard_key(Key::Tab, true, false, &mut tabs, &frame));

    let mut tooltip = StorybookWindowState {
        selected_page: "tooltip",
        ..StorybookWindowState::default()
    };
    assert!(focus_default_clickable(&mut tooltip));
    assert!(read_clipboard_text().is_none());
}

#[path = "tests/keyboard_input_keys.rs"]
mod keyboard_input_keys;
