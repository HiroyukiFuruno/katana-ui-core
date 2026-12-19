use super::*;

#[test]
fn progress_bar_core_action_updates_determinate_percent_and_mode() {
    let mut progress = ProgressBar::new("Progress").progress(false, 0);
    let target = progress.state_id().clone();
    let result = progress.apply_action(&UiAction::progress_changed(target, true, ACTION_PERCENT));
    let node: UiNode = progress.into();
    let props = node.props();

    assert!(result.handled);
    assert!(props.determinate);
    assert_eq!(ACTION_PERCENT, props.progress_percent);
    assert_eq!(UiProgressMode::Determinate, props.loading_indicator.mode);
}

#[test]
fn progress_bar_percent_labels_cover_zero_changed_and_default() {
    assert_eq!("65%", progress_labels(DEFAULT_PRESET)[PERCENT_LABEL_INDEX]);
    assert_eq!("82%", progress_labels(CHANGE_PRESET)[PERCENT_LABEL_INDEX]);
    assert_eq!("0%", progress_labels(EMPTY_PRESET)[PERCENT_LABEL_INDEX]);
}

#[test]
fn progress_bar_loading_label_option_reaches_core_props_and_render_label() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let row =
        super::super::layout_metrics::inspector_setting_row_hit_rect(PROGRESS_LABEL_SETTING_INDEX);

    assert!(apply_click(&mut state, row.x + 1, row.y + 1));

    let labels = progress_labels_for_screen_state(DEFAULT_PRESET, &state.screen_state);
    assert_eq!("settings_loading_option", state.screen_state.last_action);
    assert_eq!("atom_settings_changed", state.screen_state.last_event);
    assert_eq!("progress_bar.label=Syncing", state.screen_state.state_label);
    assert_eq!("Syncing", labels[COMPONENT_LABEL_INDEX]);
}

#[test]
fn progress_bar_preview_action_updates_meter_width() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn progress_bar_dedicated_render_uses_core_progress_bar_public_api() {
    let source = include_str!("../dedicated_dod_atom_progress_props.rs");

    assert!(source.contains("ProgressBar::new"));
    assert!(source.contains(".progress("));
    assert!(source.contains(".loading_label("));
    assert!(source.contains(".speed_ms("));
    assert!(source.contains(".dot_count("));
    assert!(source.contains(".reduced_motion("));
}

#[test]
fn progress_bar_motion_presets_are_derived_from_core_public_props() {
    let source = concat!(
        include_str!("../dedicated_dod_atom_progress.rs"),
        include_str!("../dedicated_dod_atom_progress_motion.rs")
    );

    assert!(source.contains("props.loading_indicator.speed_ms"));
    assert!(source.contains("props.loading_indicator.dot_count"));
    assert!(source.contains("props.loading_indicator.reduced_motion"));
}

#[test]
fn progress_bar_light_and_dark_surfaces_use_theme_tokens() {
    let dark = StorybookVisual.render_preset(DARK_THEME, PAGE, DEFAULT_PRESET, 0);
    let light = StorybookVisual.render_preset(LIGHT_THEME, PAGE, DEFAULT_PRESET, 0);
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let sample_x = rect.x + SAMPLE_X_OFFSET;
    let sample_y = rect.y + SAMPLE_Y_OFFSET;

    assert_ne!(
        pixel_at(&dark, sample_x, sample_y),
        pixel_at(&light, sample_x, sample_y)
    );
}
