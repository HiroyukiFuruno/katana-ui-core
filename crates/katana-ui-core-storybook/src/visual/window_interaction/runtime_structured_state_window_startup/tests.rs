use super::{
    WindowControlRuntimeState, startup_error_label, startup_retry_label,
    window_control_close_label, window_control_restore_label, window_control_visibility_label,
};

#[test]
fn window_and_startup_labels_cover_fallbacks_and_unknown_window_options_are_noops() {
    assert_eq!("pressed=Close", window_control_close_label(true));
    assert_eq!("pressed=unknown", window_control_close_label(false));
    assert_eq!("visible=true", window_control_visibility_label(true));
    assert_eq!("visible=false", window_control_visibility_label(false));
    assert_eq!("pressed=Restore", window_control_restore_label(true));
    assert_eq!("pressed=unknown", window_control_restore_label(false));
    assert_eq!("retry=true", startup_error_label(true));
    assert_eq!("retry=false", startup_error_label(false));
    assert_eq!("retry=requested", startup_retry_label(true));
    assert_eq!("retry=ignored", startup_retry_label(false));

    let mut state = WindowControlRuntimeState::default();
    state.apply_option("unknown.setting");
    assert_eq!(WindowControlRuntimeState::default(), state);
}
