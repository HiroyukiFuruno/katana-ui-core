use super::super::button_operation::{StorybookButtonOperation, button_operation_at};

use super::super::{
    StorybookCursorStyle, StorybookWindowState, apply_click, cursor_style_at_for_test,
};

use crate::catalog::StoryCatalog;

use crate::test_assert::KucTestExpect;

use crate::visual::preview_detail;

use crate::visual::visual_interaction_test_support::component_body_pixel_diff;

use crate::visual::{
    dedicated_dod_form_binary_choice_live, layout_metrics, render, storybook_ui_option_contract,
};

use std::collections::BTreeSet;

const HERO_X: usize = preview_detail::HERO_PREVIEW_X_FOR_TEST;

const HERO_Y: usize = preview_detail::HERO_PREVIEW_Y_FOR_TEST;

const CLICK_CENTER: usize = 2;

const DARK_THEME: &str = "dark";

#[path = "radio_contract_tests/radio.rs"]
mod radio;

#[path = "radio_contract_tests/radio_hit_target.rs"]
mod radio_hit_target;
