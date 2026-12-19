use super::*;
use crate::visual::preset_clicked_png::clicked_preset_screen_state;

#[test]
fn progress_bar_exposes_leaf_presets_options_and_progress_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("progress_change", spec.action);
    assert_eq!("progress_changed", spec.event);
    assert_eq!("percent=82", spec.state);
}

#[test]
fn progress_bar_presets_render_distinct_meter_bodies() {
    let determinate = StorybookVisual.render_preset(DARK_THEME, PAGE, DEFAULT_PRESET, 0);
    let changed = StorybookVisual.render_preset(DARK_THEME, PAGE, CHANGE_PRESET, 0);
    let empty = StorybookVisual.render_preset(DARK_THEME, PAGE, EMPTY_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &determinate, &changed) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &changed, &empty) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &empty, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn progress_bar_geometry_covers_empty_changed_size_and_bounds() {
    let determinate = progress_blocks(DEFAULT_PRESET);
    let changed = progress_blocks(CHANGE_PRESET);
    let empty = progress_blocks(EMPTY_PRESET);
    let sized = progress_blocks(SIZE_PRESET);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert!(changed[VALUE_INDEX].rect.width > determinate[VALUE_INDEX].rect.width);
    assert_eq!(0, empty[VALUE_INDEX].rect.width);
    assert!(sized[VALUE_INDEX].rect.width > determinate[VALUE_INDEX].rect.width);
    for block in [
        determinate[TRACK_INDEX],
        changed[VALUE_INDEX],
        sized[VALUE_INDEX],
    ] {
        assert!(component.contains(component.x + block.rect.x, component.y + block.rect.y));
        assert!(component.contains(
            component.x + block.rect.x + block.rect.width - 1,
            component.y + block.rect.y + block.rect.height - 1
        ));
    }
}

#[test]
fn progress_bar_setting_option_updates_meter_width() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn progress_bar_preview_action_updates_progress_width_and_action_state() {
    let before = progress_blocks(DEFAULT_PRESET);
    let screen_state = clicked_preset_screen_state(PAGE, DEFAULT_PRESET);
    let after = progress_blocks_for_screen_state(DEFAULT_PRESET, &screen_state);

    assert_eq!("progress_change", screen_state.last_action);
    assert_eq!("progress_changed", screen_state.last_event);
    assert!(after[VALUE_INDEX].rect.width > before[VALUE_INDEX].rect.width);
}

#[test]
fn progress_bar_percent_option_updates_state_and_meter_width() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let before = progress_blocks_for_screen_state(DEFAULT_PRESET, &state.screen_state);
    let row = super::super::layout_metrics::inspector_setting_row_hit_rect(
        PROGRESS_PERCENT_SETTING_INDEX,
    );

    assert!(apply_click(&mut state, row.x + 1, row.y + 1));

    let after = progress_blocks_for_screen_state(DEFAULT_PRESET, &state.screen_state);
    assert_eq!("settings_progress_option", state.screen_state.last_action);
    assert_eq!("atom_settings_changed", state.screen_state.last_event);
    assert_eq!("progress_bar.percent=82", state.screen_state.state_label);
    assert_eq!(82, state.screen_state.progress_percent());
    assert!(state.screen_state.has_progress_state());
    assert!(after[VALUE_INDEX].rect.width > before[VALUE_INDEX].rect.width);
}

#[test]
fn progress_bar_meter_width_matches_core_progress_props() {
    let mut screen_state = StorybookScreenState::default();
    screen_state.register_preview_action(PAGE);
    let blocks = progress_blocks_for_screen_state(DEFAULT_PRESET, &screen_state);

    assert_eq!(
        core_progress_width(screen_state.progress_percent()),
        blocks[VALUE_INDEX].rect.width
    );
}

pub(super) fn progress_blocks(
    preset_index: usize,
) -> [super::super::dedicated_dod_atom_progress::ProgressBlockSnapshot; PROGRESS_BLOCK_COUNT] {
    let screen_state = StorybookScreenState::default();
    progress_blocks_for_screen_state(preset_index, &screen_state)
}

pub(super) fn progress_blocks_for_screen_state(
    preset_index: usize,
    screen_state: &StorybookScreenState,
) -> [super::super::dedicated_dod_atom_progress::ProgressBlockSnapshot; PROGRESS_BLOCK_COUNT] {
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let scenario = scenario(preset_index, screen_state);

    super::super::dedicated_dod_atom_progress::progress_blocks_for_test(&colors, scenario)
}

pub(super) fn progress_labels(preset_index: usize) -> [&'static str; PROGRESS_LABEL_COUNT] {
    let screen_state = StorybookScreenState::default();
    progress_labels_for_screen_state(preset_index, &screen_state)
}

pub(super) fn progress_labels_for_screen_state(
    preset_index: usize,
    screen_state: &StorybookScreenState,
) -> [&'static str; PROGRESS_LABEL_COUNT] {
    let scenario = scenario(preset_index, screen_state);

    super::super::dedicated_dod_atom_progress::progress_labels_for_test(scenario)
}

pub(super) fn scenario<'a>(
    preset_index: usize,
    screen_state: &'a StorybookScreenState,
) -> ScenarioContext<'a> {
    ScenarioContext {
        selected_page: PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        screen_state,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
    }
}

pub(super) fn core_progress_width(percent: u8) -> usize {
    let node: UiNode = ProgressBar::new("Progress").progress(true, percent).into();
    CORE_PROGRESS_TRACK_WIDTH * usize::from(node.props().progress_percent) / PERCENT_SCALE
}
