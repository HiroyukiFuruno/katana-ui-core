use super::{StorybookScreenState, TextAreaInputKey};
use crate::visual::storybook_ui_option_contract::StorybookUiOptionContract;
use crate::visual::text_area_screen_state::DEFAULT_TEXT_AREA_INSTANCE;

#[test]
fn text_area_keys_cover_newline_submit_blocking_caret_and_resize_paths() {
    let instance = DEFAULT_TEXT_AREA_INSTANCE;
    let mut state = StorybookScreenState::default();
    assert!(!state.update_text_area_caret_visibility_for(instance, 30));
    assert!(!state.register_text_area_resize_drag_for(instance, 0, 0));

    state.register_text_area_focus_for(instance, false, false);
    assert!(state.register_text_area_key_for(instance, TextAreaInputKey::Newline));
    assert!(state.register_text_area_key_for(instance, TextAreaInputKey::Submit));
    assert!(state.register_text_area_resize_drag_for(instance, 12, 8));
    assert!(!state.register_text_area_resize_drag_for(instance, 12, 8));

    let mut readonly = StorybookScreenState::default();
    readonly.register_text_area_focus_for(instance, true, false);
    assert!(readonly.register_text_area_key_for(instance, TextAreaInputKey::Newline));
    assert_eq!("text_area_readonly_blocked", readonly.last_action);
    assert!(readonly.register_text_area_key_for(instance, TextAreaInputKey::Submit));
    assert_eq!("text_area_submit", readonly.last_action);
}

#[test]
fn text_area_value_update_covers_vertical_scroll_enabled_runtime() {
    let instance = DEFAULT_TEXT_AREA_INSTANCE;
    let mut state = StorybookScreenState::default();
    state.apply_text_area_contract_option_for(
        instance,
        StorybookUiOptionContract::new("text_area.vertical_scroll_enabled", "false", "true"),
    );
    state.register_text_area_focus_for(instance, false, false);
    assert!(state.register_text_area_key_for(instance, TextAreaInputKey::Character('x')));
}
