use super::dedicated_dod_form_binary_choice_live;

use super::layout_metrics::LayoutRect;

use super::preview_detail;

use super::render;

use super::window_interaction::{StorybookWindowState, apply_click, apply_hover_at};

use crate::requirements::StoryRequirements;

use crate::visual::interaction_spec::StorybookInteractionSpec;

#[cfg(test)]
use std::sync::OnceLock;

include!("live_interaction_audit_modules.rs");

#[cfg(test)]
pub(super) use live_interaction_audit_progress::{
    progress_indeterminate_segment_motion_scenario, progress_timed_cycle_scenario,
    progress_timed_tick_scenario,
};

pub use live_interaction_audit_report::{
    StorybookLiveInteractionAuditReport, StorybookLiveInteractionScenario,
};

#[cfg(test)]
pub(super) use live_interaction_audit_text_selection::scenarios as text_selection_scenarios;

const DARK_THEME: &str = "dark";

const CHECKBOX_PAGE: &str = "checkbox";

const RADIO_PAGE: &str = "radio";

const CLICK_OFFSET: usize = 4;

#[cfg(test)]
static LIVE_INTERACTION_AUDIT_REPORT: OnceLock<StorybookLiveInteractionAuditReport> =
    OnceLock::new();

fn checkbox_row_click_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(CHECKBOX_PAGE);
    let before = render_state(CHECKBOX_PAGE, &state);
    let row = binary_choice_row(CHECKBOX_PAGE);
    let clicked = apply_click(&mut state, row.x + CLICK_OFFSET, row.y + CLICK_OFFSET);
    let after = render_state(CHECKBOX_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(CHECKBOX_PAGE, &before, &after);
    let passed = clicked
        && state.screen_state.is_checkbox_checked()
        && state.screen_state.last_action == "checkbox_toggle"
        && state.screen_state.last_event == "checked_changed"
        && body_pixel_diff > 0;
    scenario(
        CHECKBOX_PAGE,
        "row_click",
        "pointer",
        clicked,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn radio_row_click_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(RADIO_PAGE);
    let before = render_state(RADIO_PAGE, &state);
    let row = binary_choice_row(RADIO_PAGE);
    let clicked = apply_click(&mut state, row.x + CLICK_OFFSET, row.y + CLICK_OFFSET);
    let after = render_state(RADIO_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(RADIO_PAGE, &before, &after);
    let passed = clicked
        && state.screen_state.is_radio_selected()
        && state.screen_state.last_action == "radio_select"
        && state.screen_state.last_event == "radio_selected"
        && body_pixel_diff > 0;
    scenario(
        RADIO_PAGE,
        "row_click",
        "pointer",
        clicked,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn binary_choice_row(page: &str) -> super::layout_metrics::LayoutRect {
    let origin = preview_detail::component_action_hit_rect(page);
    dedicated_dod_form_binary_choice_live::row_rect(0, origin.x, origin.y)
}

fn rect_pixel_diff(rect: LayoutRect, before: &super::Canvas, after: &super::Canvas) -> usize {
    let mut count = 0;
    let max_y = (rect.y + rect.height)
        .min(before.height())
        .min(after.height());
    let max_x = (rect.x + rect.width).min(before.width()).min(after.width());
    for y in rect.y..max_y {
        for x in rect.x..max_x {
            let index = y * before.width() + x;
            if before.pixels()[index] != after.pixels()[index] {
                count += 1;
            }
        }
    }
    count
}

fn page_state(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}

#[cfg(test)]
#[path = "live_interaction_audit/tests.rs"]
mod tests;

#[path = "live_interaction_audit/interaction_live_scenario.rs"]
mod interaction_live_scenario;
pub(super) use interaction_live_scenario::live_interaction_audit_report;
use interaction_live_scenario::{component_body_pixel_diff, render_state, scenario};
