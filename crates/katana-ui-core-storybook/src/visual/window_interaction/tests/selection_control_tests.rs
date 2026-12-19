use super::super::{StorybookWindowState, apply_click};

use crate::catalog::StoryCatalog;

use crate::visual::dedicated_dod_form_combo_live;

use crate::visual::dedicated_dod_form_input_live;

use crate::visual::dedicated_dod_form_select_live;

use crate::visual::dedicated_dod_form_selection_list_live;

use crate::visual::visual_interaction_test_support::component_body_pixel_diff;

use crate::visual::{layout_metrics::LayoutRect, selection_control_metrics as sc};

use crate::visual::{preview_detail, render};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::molecule;

use std::collections::BTreeSet;

const SELECT_BOX_PAGE: &str = "select-box";

const COMBO_BOX_PAGE: &str = "combo-box";

const SEARCH_BOX_PAGE: &str = "search-box";

const SELECTION_LIST_PAGE: &str = "selection-list";

const COMPONENT_BODY_DIFF_THRESHOLD: usize = 80;

const CLICK_CENTER: usize = 2;

const TRIGGER_X_OFFSET: usize = 20;

const TRIGGER_Y_OFFSET: usize = 34;

const OPTION_X_OFFSET: usize = 20;

const SELECT_DARK_OPTION_Y_OFFSET: usize = 90;

const COMBO_TWO_OPTION_Y_OFFSET: usize = 80;

const SEARCH_FIELD_Y: usize = 36;

const SEARCH_FIELD_X: usize = 18;

const SEARCH_FIELD_WIDTH: usize = 210;

const SEARCH_FIELD_HEIGHT: usize = 34;

const SEARCH_CLEAR_X: usize = 208;

const SEARCH_CLEAR_Y: usize = 46;

const SEARCH_CLEAR_SIZE: usize = 14;

const SEARCH_STATUS_X: usize = 246;

const SEARCH_STATUS_Y: usize = 76;

const SEARCH_STATUS_WIDTH: usize = 84;

const SEARCH_STATUS_HEIGHT: usize = 20;

const SEARCH_STATUS_GAP: usize = 8;

const SEARCH_STATUS_ROW_COUNT: usize = 3;

#[path = "selection_control_tests/list_selection.rs"]
mod list_selection;

#[path = "selection_control_tests/buttons_control.rs"]
mod buttons_control;

#[path = "selection_control_tests/action_box_catalog.rs"]
mod action_box_catalog;

#[path = "selection_control_tests/contract_core_matches.rs"]
mod contract_core_matches;

#[path = "selection_control_tests/box_not_combo.rs"]
mod box_not_combo;

#[path = "selection_control_tests/state_actions_apply.rs"]
mod state_actions_apply;

#[path = "selection_control_tests/box_buttons_control.rs"]
mod box_buttons_control;

#[path = "selection_control_tests/box_state_option.rs"]
mod box_state_option;
use box_state_option::{render_state, state_for};
