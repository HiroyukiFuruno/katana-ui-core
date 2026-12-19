use super::super::{StorybookWindowState, apply_click};

use crate::catalog::StoryPresetLabels;

use crate::requirements::StoryRequirements;

use crate::visual::button_options::{StorybookButtonOptionControl, control_rect, is_button_page};

use crate::visual::interaction_spec::StorybookInteractionSpec;

use crate::visual::storybook_ui_option_contract;

use crate::visual::visual_interaction_test_support::component_body_pixel_diff;

use crate::visual::{layout_metrics, preview_detail, render};

const CLICK_POINT_OFFSET: usize = 1;

const COMPONENT_BODY_REPAINT_THRESHOLD: usize = 80;

const PRESET_BODY_REPAINT_THRESHOLD: usize = 16;

const SECOND_PRESET_INDEX: usize = 1;

const PRIMARY_INSTANCE: &str = "required.primary";

const SECONDARY_INSTANCE: &str = "required.secondary";

fn assert_required_page_keeps_window_interaction_instances_separate(page: &'static str) {
    let mut state = StorybookWindowState::default();
    let spec = StorybookInteractionSpec::for_page(page);

    state.select_page(page);
    state.select_instance(PRIMARY_INSTANCE);
    assert_preview_click(&mut state, page);
    let primary_state = state.screen_state.clone();
    assert_eq!(
        spec.action, primary_state.last_action,
        "{page} primary action"
    );

    state.select_instance(SECONDARY_INSTANCE);
    assert_default_instance_state(page, &state.screen_state);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(
        primary_state, state.screen_state,
        "{page} lost primary instance"
    );

    state.select_instance(SECONDARY_INSTANCE);
    assert_default_instance_state(page, &state.screen_state);
}

fn assert_default_instance_state(
    page: &str,
    state: &crate::visual::screen_state::StorybookScreenState,
) {
    assert_eq!(0, state.action_count, "{page} leaked instance action count");
    assert_eq!("none", state.last_action, "{page} leaked instance action");
    assert_eq!("none", state.last_event, "{page} leaked instance event");
    assert_eq!("idle", state.state_label, "{page} leaked instance state");
}

fn assert_preset_tabs_repaint_component_body(page: &'static str) {
    let presets = StoryPresetLabels::for_page(page);
    let base = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let before = render_state(&base);

    let Some((index, label)) = presets
        .iter()
        .copied()
        .enumerate()
        .find(|(index, _)| *index > 0)
    else {
        return;
    };
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    state.select_preset(index);
    let after = render_state(&state);
    let diff = component_body_pixel_diff(page, &before, &after);
    assert!(
        diff > PRESET_BODY_REPAINT_THRESHOLD,
        "{page} preset `{label}` did not repaint component body: diff={diff}"
    );
}

fn assert_settings_result(
    page: &str,
    _spec: StorybookInteractionSpec,
    state: StorybookWindowState,
) {
    assert_eq!(1, state.screen_state.settings_revision, "{page} setting");
    if is_button_page(page) {
        assert_eq!(
            "label", state.screen_state.last_setting,
            "{page} setting option"
        );
        assert_eq!(
            "保存する", state.screen_state.last_setting_value,
            "{page} setting value"
        );
        return;
    }
    assert_eq!(
        first_option_for_page(page).setting,
        state.screen_state.last_setting,
        "{page} setting option"
    );
    assert_eq!(
        first_option_for_page(page).after,
        state.screen_state.last_setting_value,
        "{page} setting value"
    );
}

fn first_option_for_page(page: &str) -> storybook_ui_option_contract::StorybookUiOptionContract {
    storybook_ui_option_contract::options_for_page(page)
        .first()
        .copied()
        .unwrap_or_else(|| {
            storybook_ui_option_contract::StorybookUiOptionContract::new(
                "option",
                "unchanged",
                "changed",
            )
        })
}

#[path = "required_page_tests/page_required_click.rs"]
mod page_required_click;
use page_required_click::{assert_preview_click, assert_setting_click};

#[path = "required_page_tests/page_required_state.rs"]
mod page_required_state;
use page_required_state::{other_page_for, render_state};
