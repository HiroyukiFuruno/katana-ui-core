use crate::visual::Canvas;

use crate::visual::window_interaction::{apply_hover_at, focus_clickable_at_for_audit};

use super::{
    StorybookLiveInteractionScenario, component_body_pixel_diff, page_state, render_state, scenario,
};

const PAGE: &str = "tooltip";

const CLICK_OFFSET: usize = 4;

const BUBBLE_X: usize = 112;

const BUBBLE_Y: usize = 34;

const BUBBLE_WIDTH: usize = 132;

const BUBBLE_HEIGHT: usize = 26;

const BUBBLE_SAMPLE_OFFSET: usize = 8;

fn tooltip_hover_bubble_geometry_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let before = render_state(PAGE, &state);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(PAGE, &state);
    let component = super::preview_detail::component_action_hit_rect(PAGE);
    let bubble_x = component.x + BUBBLE_X;
    let bubble_y = component.y + BUBBLE_Y;
    let anchor_center_x = target.x + target.width / 2;
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before, &after);
    let bubble_sample_changed =
        pixel_at(&before, bubble_x, bubble_y) != pixel_at(&after, bubble_x, bubble_y);
    let bubble_inside = component.contains(bubble_x, bubble_y)
        && component.contains(bubble_x + BUBBLE_WIDTH - 1, bubble_y + BUBBLE_HEIGHT - 1);
    let covers_anchor = bubble_x <= anchor_center_x && anchor_center_x <= bubble_x + BUBBLE_WIDTH;
    let above_anchor = bubble_y + BUBBLE_HEIGHT < target.y;
    let passed = hovered
        && bubble_sample_changed
        && bubble_inside
        && covers_anchor
        && above_anchor
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_hover_bubble_geometry",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn tooltip_focus_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let before = render_state(PAGE, &state);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let focused =
        focus_clickable_at_for_audit(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before, &after);
    let passed = focused
        && state.screen_state.last_action == "tooltip_focus"
        && state.screen_state.last_event == "tooltip_focused"
        && state.screen_state.state_label == "hover=true focus=true"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_focus_open",
        "focus",
        focused,
        passed,
        body_pixel_diff,
        &state,
    )
}

#[path = "live_interaction_audit_tooltip/hover_scenario_tooltip.rs"]
mod hover_scenario_tooltip;
use hover_scenario_tooltip::pixel_at;
pub(super) use hover_scenario_tooltip::scenarios;
