use super::button_options::{StorybookButtonOptionControl, control_rect, is_button_page};

use super::interaction_spec::StorybookInteractionSpec;

use super::legacy_01_24_contract::{LegacyPageContract, legacy_01_24_contracts};

use super::legacy_01_24_expected_kind::expected_kind;

use super::visual_interaction_test_support::component_body_pixel_diff;

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{Canvas, layout_metrics, preview_detail, render, storybook_ui_option_contract};

use crate::StoryCatalog;

use crate::catalog::StoryPresetLabels;

use katana_ui_core::render_model::{UiNode, UiNodeKind};

use std::collections::BTreeSet;

const FIRST_LEGACY_NUMBER: u8 = 1;

const LAST_LEGACY_NUMBER: u8 = 24;

const CLICK_POINT_OFFSET: usize = 1;

const BODY_REPAINT_THRESHOLD: usize = 80;

const SECOND_PRESET_INDEX: usize = 1;

const CHECKBOX_CHECKED_PRESET_INDEX: usize = 1;

const CHECKBOX_DISABLED_PRESET_INDEX: usize = 2;

const CHECKBOX_FOCUS_PRESET_INDEX: usize = 3;

const TOGGLE_ON_PRESET_INDEX: usize = 1;

#[path = "legacy_01_24_state_isolation_tests.rs"]
mod legacy_01_24_state_isolation_tests;

fn assert_setting(case: &LegacyPageContract, state: &StorybookWindowState) {
    if is_button_page(case.page) {
        assert_eq!(
            "button_option_apply", state.screen_state.last_action,
            "{} button action",
            case.label
        );
        assert_eq!(
            "border", state.screen_state.last_setting,
            "{} button option",
            case.label
        );
        return;
    }
    assert_eq!(
        first_option_for_page(case.page).setting,
        state.screen_state.last_setting,
        "{} setting",
        case.label
    );
    assert_eq!(
        first_option_for_page(case.page).after,
        state.screen_state.last_setting_value,
        "{} value",
        case.label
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

fn other_page(page: &str) -> &'static str {
    if page == "text" { "icon" } else { "text" }
}

fn other_preset_index(page: &str, stored_preset_index: usize) -> usize {
    if stored_preset_index == SECOND_PRESET_INDEX {
        return 0;
    }
    SECOND_PRESET_INDEX.min(StoryPresetLabels::for_page(page).len().saturating_sub(1))
}

fn expected_preset_default_state_label(page: &str, preset_index: usize) -> &'static str {
    match (page, preset_index) {
        ("checkbox", CHECKBOX_CHECKED_PRESET_INDEX) | ("toggle", TOGGLE_ON_PRESET_INDEX) => {
            "checked=true"
        }
        ("checkbox", CHECKBOX_DISABLED_PRESET_INDEX) => "disabled=true",
        ("checkbox", CHECKBOX_FOCUS_PRESET_INDEX) => "focused=true",
        _ => "idle",
    }
}

#[path = "legacy_01_24_contract_tests/legacy_01_24_contract.rs"]
mod legacy_01_24_contract;
use legacy_01_24_contract::{click_preview, click_settings};
