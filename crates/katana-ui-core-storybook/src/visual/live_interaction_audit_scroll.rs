use crate::visual::dedicated_tabs_metrics::{STRIP_X, STRIP_Y};

use crate::visual::preview_detail;

use crate::visual::window_interaction::{
    apply_clickable_keyboard_activation_for_audit, apply_hover_at,
    apply_scroll_area_drag_for_audit, apply_scroll_area_resize_for_audit,
    apply_scroll_area_scroll_for_audit, apply_scroll_delta_x_at_for_audit,
    focus_clickable_at_for_audit,
};

use super::{
    StorybookLiveInteractionScenario, component_body_pixel_diff, page_state, render_state, scenario,
};

const TABS_PAGE: &str = "tabs";

const CLOSEABLE_TAB_STRIP_PAGE: &str = "closeable-tab-strip";

const SCROLL_AREA_PAGE: &str = "scroll-area";

const HORIZONTAL_SCROLL_DELTA: f32 = 96.0;

const CLICK_OFFSET: usize = 4;

fn scroll_area_keyboard_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SCROLL_AREA_PAGE);
    let target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before = render_state(SCROLL_AREA_PAGE, &state);
    let activated = apply_clickable_keyboard_activation_for_audit(&mut state);
    let after = render_state(SCROLL_AREA_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after);
    let passed = focused
        && activated
        && state.screen_state.last_action == "scroll_area_keyboard_scroll"
        && state.screen_state.last_event == "scroll_area_scrolled"
        && state.screen_state.state_label == "keyboard=36"
        && state.screen_state.live.scroll_area.offset_y() > 0
        && body_pixel_diff > 0;
    scenario(
        SCROLL_AREA_PAGE,
        "scroll_area_keyboard_scroll",
        "keyboard",
        activated,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn scroll_area_resize_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(SCROLL_AREA_PAGE);
    let before = render_state(SCROLL_AREA_PAGE, &state);
    let target = preview_detail::component_action_hit_rect(SCROLL_AREA_PAGE);
    let resized = apply_scroll_area_resize_for_audit(
        &mut state,
        target.x + CLICK_OFFSET,
        target.y + CLICK_OFFSET,
    );
    let after = render_state(SCROLL_AREA_PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(SCROLL_AREA_PAGE, &before, &after);
    let passed = resized
        && state.screen_state.last_action == "scrollbar_visibility_changed"
        && state.screen_state.last_event == "scroll_area_resized"
        && state.screen_state.state_label == "resize=viewport"
        && state.screen_state.live.scroll_area.resized()
        && body_pixel_diff > 0;
    scenario(
        SCROLL_AREA_PAGE,
        "scroll_area_resize",
        "resize",
        resized,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_scroll/scenario_scroll_area.rs"]
mod scenario_scroll_area;
pub(super) use scenario_scroll_area::scenarios;
