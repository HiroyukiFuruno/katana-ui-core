use super::{
    BUBBLE_SAMPLE_OFFSET, BUBBLE_X, BUBBLE_Y, CLICK_OFFSET, Canvas, PAGE,
    StorybookLiveInteractionScenario, apply_hover_at, component_body_pixel_diff, page_state,
    render_state, scenario, tooltip_focus_scenario, tooltip_hover_bubble_geometry_scenario,
};

pub(in super::super) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    if page != PAGE {
        return Vec::new();
    }
    vec![
        tooltip_anchor_hover_open_scenario(),
        tooltip_idle_bubble_hidden_until_hover_scenario(),
        tooltip_hover_idempotent_scenario(),
        tooltip_hover_leave_close_scenario(),
        tooltip_window_hover_clear_close_scenario(),
        tooltip_hover_bubble_geometry_scenario(),
        tooltip_focus_scenario(),
    ]
}

pub(super) fn tooltip_anchor_hover_open_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let before = render_state(PAGE, &state);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before, &after);
    let passed = hovered
        && state.screen_state.last_action == "tooltip_hover"
        && state.screen_state.last_event == "tooltip_opened"
        && state.screen_state.state_label == "hover=true focus=true"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_anchor_hover_open",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn tooltip_idle_bubble_hidden_until_hover_scenario() -> StorybookLiveInteractionScenario
{
    let idle_state = page_state(PAGE);
    let before = render_state(PAGE, &idle_state);
    let mut state = page_state(PAGE);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(PAGE, &state);
    let component = super::super::preview_detail::component_action_hit_rect(PAGE);
    let sample_x = component.x + BUBBLE_X + BUBBLE_SAMPLE_OFFSET;
    let sample_y = component.y + BUBBLE_Y + BUBBLE_SAMPLE_OFFSET;
    let hidden_before =
        pixel_at(&before, sample_x, sample_y) != pixel_at(&after, sample_x, sample_y);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before, &after);
    let passed = hovered
        && hidden_before
        && state.screen_state.last_action == "tooltip_hover"
        && state.screen_state.last_event == "tooltip_opened"
        && state.screen_state.state_label == "hover=true focus=true"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_idle_bubble_hidden_until_hover",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn tooltip_hover_idempotent_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let before = render_state(PAGE, &state);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before, &after);
    let action_count = state.screen_state.action_count;
    let repeated = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let passed = hovered
        && repeated
        && state.screen_state.action_count == action_count
        && state.screen_state.last_action == "tooltip_hover"
        && state.screen_state.last_event == "tooltip_opened"
        && state.screen_state.state_label == "hover=true focus=true"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_hover_idempotent",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn tooltip_hover_leave_close_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before_close = render_state(PAGE, &state);
    let component = super::super::preview_detail::component_action_hit_rect(PAGE);
    let closed = apply_hover_at(
        &mut state,
        component.x + CLICK_OFFSET,
        component.y + CLICK_OFFSET,
    );
    let after_close = render_state(PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before_close, &after_close);
    let passed = hovered
        && closed
        && state.screen_state.last_action == "tooltip_hover"
        && state.screen_state.last_event == "tooltip_closed"
        && state.screen_state.state_label == "hover=false focus=false"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_hover_leave_close",
        "hover",
        closed,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn tooltip_window_hover_clear_close_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(PAGE);
    let target = crate::visual::dedicated_tooltip::anchor_hit_rect(state.preset_index);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let before_close = render_state(PAGE, &state);
    let closed = crate::visual::window::clear_hover_for_audit(&mut state);
    let after_close = render_state(PAGE, &state);
    let body_pixel_diff = component_body_pixel_diff(PAGE, &before_close, &after_close);
    let passed = hovered
        && closed
        && state.screen_state.last_action == "tooltip_hover"
        && state.screen_state.last_event == "tooltip_closed"
        && state.screen_state.state_label == "hover=false focus=false"
        && body_pixel_diff > 0;
    scenario(
        PAGE,
        "tooltip_window_hover_clear_close",
        "hover",
        closed,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}
