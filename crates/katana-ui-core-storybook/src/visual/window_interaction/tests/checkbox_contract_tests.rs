use super::super::button_operation::{StorybookButtonOperation, button_operation_at};

use super::super::{
    StorybookCursorStyle, StorybookWindowState, apply_click, cursor_style_at_for_test,
};

use crate::catalog::StoryCatalog;

use crate::visual::preview_detail;

use crate::visual::{Canvas, dedicated_dod_form_binary_choice_live, layout_metrics, render};

use katana_ui_core::atom::Checkbox;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use std::collections::BTreeSet;

const HERO_X: usize = preview_detail::HERO_PREVIEW_X_FOR_TEST;

const HERO_Y: usize = preview_detail::HERO_PREVIEW_Y_FOR_TEST;

const CLICK_CENTER: usize = 2;

const CHECKBOX_CHECKED_PRESET_INDEX: usize = 1;

const CHECKBOX_ACCENT: u32 = 0x569cd6;

const CHECKBOX_GLYPH: u32 = 0xf8fafc;

#[test]
fn checkbox_control_buttons_apply_expected_actions_and_state_changes() {
    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let read =
        dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(HERO_X, HERO_Y);
    let toggle = dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(HERO_X, HERO_Y);
    let row = dedicated_dod_form_binary_choice_live::checkbox_row_rect(0, HERO_X, HERO_Y);

    assert!(apply_click(
        &mut state,
        read.x + CLICK_CENTER,
        read.y + CLICK_CENTER
    ));
    assert_eq!("checkbox_state_read", state.screen_state.last_action);
    assert_eq!("checked_read", state.screen_state.last_event);
    assert_eq!("checked=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());

    assert!(apply_click(
        &mut state,
        toggle.x + CLICK_CENTER,
        toggle.y + CLICK_CENTER
    ));
    assert_eq!("checkbox_toggle", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=true", state.screen_state.state_label);
    assert!(state.screen_state.is_checkbox_checked());

    assert!(apply_click(
        &mut state,
        row.x + CLICK_CENTER,
        row.y + CLICK_CENTER
    ));
    assert_eq!("checkbox_toggle", state.screen_state.last_action);
    assert_eq!("before=true after=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());

    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    assert_eq!("checkbox_reset", state.screen_state.last_action);
    assert_eq!("checked_changed", state.screen_state.last_event);
    assert_eq!("before=false after=false", state.screen_state.state_label);
    assert!(!state.screen_state.is_checkbox_checked());
}

#[test]
fn checkbox_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let checkbox = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == "checkbox")
        .ok_or_else(|| "checkbox story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = checkbox
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "checkbox_state_read" | "checkbox_toggle" | "checkbox_reset"
            )
        })
        .collect();

    let mut state = StorybookWindowState {
        selected_page: "checkbox",
        ..StorybookWindowState::default()
    };
    let read =
        dedicated_dod_form_binary_choice_live::checkbox_state_read_button_rect(HERO_X, HERO_Y);
    let toggle = dedicated_dod_form_binary_choice_live::checkbox_toggle_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::checkbox_reset_button_rect(HERO_X, HERO_Y);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        (read.x + CLICK_CENTER, read.y + CLICK_CENTER),
        (toggle.x + CLICK_CENTER, toggle.y + CLICK_CENTER),
        (reset.x + CLICK_CENTER, reset.y + CLICK_CENTER),
    ] {
        assert!(apply_click(&mut state, point.0, point.1));
        visual_actions.insert(state.screen_state.last_action.to_string());
    }

    assert_eq!(catalog_actions, visual_actions);
    Ok(())
}

#[path = "checkbox_contract_tests/checkbox_checked_keep.rs"]
mod checkbox_checked_keep;
use checkbox_checked_keep::{pixel_at, text_in_rect};

#[path = "checkbox_contract_tests/checkbox_hit_row.rs"]
mod checkbox_hit_row;
use checkbox_hit_row::render_checkbox;
