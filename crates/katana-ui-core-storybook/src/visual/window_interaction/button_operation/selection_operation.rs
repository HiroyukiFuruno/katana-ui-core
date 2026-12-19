use super::{StorybookButtonOperation, StorybookWindowState};

use crate::visual::dedicated_dod_form_combo_live as combo_live;

use crate::visual::dedicated_dod_form_input_live as input_live;

use crate::visual::dedicated_dod_form_select_live as select_live;

use crate::visual::dedicated_dod_form_selection_list_live as selection_list_live;

use crate::visual::layout_metrics::LayoutRect;

use crate::visual::preview_detail;

use crate::visual::selection_control_metrics;

use crate::visual::selection_screen_state::SelectionScreenAction;

const FIRST_DYNAMIC_OPTION_INDEX: usize = 1;

pub(super) struct SelectionOperation;

fn search_button_operation_at(
    page: &str,
    component: LayoutRect,
    x: usize,
    y: usize,
) -> Option<StorybookButtonOperation> {
    if page != "search-box" {
        return None;
    }
    if input_live::search_inline_clear_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchClear);
    }
    if input_live::search_field_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchTypeQuery);
    }
    if input_live::search_state_read_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchStateRead);
    }
    if input_live::search_type_query_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchTypeQuery);
    }
    if input_live::search_submit_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchSubmit);
    }
    if input_live::search_clear_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchClear);
    }
    if input_live::search_case_toggle_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchCaseToggle);
    }
    if input_live::search_regex_toggle_button_rect(component.x, component.y).contains(x, y) {
        return Some(StorybookButtonOperation::SearchRegexToggle);
    }
    None
}

#[path = "selection_operation/operation_at_selection.rs"]
mod operation_at_selection;
