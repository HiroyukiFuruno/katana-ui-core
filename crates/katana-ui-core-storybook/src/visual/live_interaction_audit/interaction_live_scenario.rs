use super::{
    CHECKBOX_PAGE, CLICK_OFFSET, DARK_THEME, RADIO_PAGE, StoryRequirements,
    StorybookInteractionSpec, StorybookLiveInteractionAuditReport,
    StorybookLiveInteractionScenario, StorybookWindowState, apply_click, apply_hover_at,
    checkbox_row_click_scenario, live_interaction_audit_accordion,
    live_interaction_audit_breadcrumb, live_interaction_audit_card,
    live_interaction_audit_checkbox, live_interaction_audit_checkbox_disabled,
    live_interaction_audit_checkbox_multi, live_interaction_audit_checkbox_snapshot,
    live_interaction_audit_checkbox_state_read, live_interaction_audit_checkbox_visual,
    live_interaction_audit_chip, live_interaction_audit_clickable,
    live_interaction_audit_code_diff, live_interaction_audit_color_picker,
    live_interaction_audit_command_palette, live_interaction_audit_context,
    live_interaction_audit_form_field, live_interaction_audit_list,
    live_interaction_audit_list_navigation, live_interaction_audit_modal,
    live_interaction_audit_popover, live_interaction_audit_progress, live_interaction_audit_radio,
    live_interaction_audit_scroll, live_interaction_audit_search, live_interaction_audit_selection,
    live_interaction_audit_slide_control, live_interaction_audit_split_pane,
    live_interaction_audit_tabs, live_interaction_audit_text_entry,
    live_interaction_audit_text_selection, live_interaction_audit_toast_stack,
    live_interaction_audit_toggle, live_interaction_audit_toolbar, live_interaction_audit_tooltip,
    page_state, preview_detail, radio_row_click_scenario, rect_pixel_diff, render,
};
#[cfg(test)]
use crate::visual::live_interaction_audit::LIVE_INTERACTION_AUDIT_REPORT;

#[cfg(test)]
pub(in super::super) fn live_interaction_audit_report() -> StorybookLiveInteractionAuditReport {
    LIVE_INTERACTION_AUDIT_REPORT
        .get_or_init(live_interaction_audit_report_uncached)
        .clone()
}

#[cfg(not(test))]
pub(in super::super) fn live_interaction_audit_report() -> StorybookLiveInteractionAuditReport {
    live_interaction_audit_report_uncached()
}

pub(super) fn live_interaction_audit_report_uncached() -> StorybookLiveInteractionAuditReport {
    let scenarios = StoryRequirements::required_pages()
        .iter()
        .copied()
        .flat_map(live_interaction_scenarios)
        .collect();
    StorybookLiveInteractionAuditReport { scenarios }
}

pub(super) fn live_interaction_scenarios(
    page: &'static str,
) -> Vec<StorybookLiveInteractionScenario> {
    let pointer = match page {
        CHECKBOX_PAGE => checkbox_row_click_scenario(),
        RADIO_PAGE => radio_row_click_scenario(),
        _ => preview_click_scenario(page),
    };
    let mut scenarios = vec![pointer];
    let hover = hover_scenario(page);
    if hover.passed {
        scenarios.push(hover);
    }
    scenarios.extend(live_interaction_audit_card::scenarios(page));
    scenarios.extend(live_interaction_audit_breadcrumb::scenarios(page));
    scenarios.extend(live_interaction_audit_accordion::scenarios(page));
    scenarios.extend(live_interaction_audit_chip::scenarios(page));
    scenarios.extend(live_interaction_audit_clickable::scenarios(page));
    scenarios.extend(live_interaction_audit_code_diff::scenarios(page));
    scenarios.extend(live_interaction_audit_color_picker::scenarios(page));
    scenarios.extend(live_interaction_audit_command_palette::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox_disabled::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox_multi::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox_snapshot::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox_state_read::scenarios(page));
    scenarios.extend(live_interaction_audit_checkbox_visual::scenarios(page));
    scenarios.extend(live_interaction_audit_radio::scenarios(page));
    scenarios.extend(live_interaction_audit_text_entry::scenarios(page));
    scenarios.extend(live_interaction_audit_text_selection::scenarios(page));
    scenarios.extend(live_interaction_audit_context::scenarios(page));
    scenarios.extend(live_interaction_audit_form_field::scenarios(page));
    scenarios.extend(live_interaction_audit_list::scenarios(page));
    scenarios.extend(live_interaction_audit_list_navigation::scenarios(page));
    scenarios.extend(live_interaction_audit_modal::scenarios(page));
    scenarios.extend(live_interaction_audit_popover::scenarios(page));
    scenarios.extend(live_interaction_audit_progress::scenarios(page));
    scenarios.extend(live_interaction_audit_scroll::scenarios(page));
    scenarios.extend(live_interaction_audit_search::scenarios(page));
    scenarios.extend(live_interaction_audit_selection::scenarios(page));
    scenarios.extend(live_interaction_audit_slide_control::scenarios(page));
    scenarios.extend(live_interaction_audit_split_pane::scenarios(page));
    scenarios.extend(live_interaction_audit_tabs::scenarios(page));
    scenarios.extend(live_interaction_audit_toggle::scenarios(page));
    scenarios.extend(live_interaction_audit_toast_stack::scenarios(page));
    scenarios.extend(live_interaction_audit_toolbar::scenarios(page));
    scenarios.extend(live_interaction_audit_tooltip::scenarios(page));
    scenarios
}

pub(super) fn preview_click_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let before = render_state(page, &state);
    let target = preview_detail::component_action_hit_rect(page);
    let clicked = apply_click(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(page, &state);
    let body_pixel_diff = component_body_pixel_diff(page, &before, &after);
    let spec = StorybookInteractionSpec::for_page(page);
    let passed = clicked
        && state.screen_state.last_action == spec.action
        && state.screen_state.last_event == spec.event
        && state.screen_state.state_label == spec.state
        && body_pixel_diff > 0;
    scenario(
        page,
        "preview_click",
        "pointer",
        clicked,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn hover_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let before = render_state(page, &state);
    let target = preview_detail::component_action_hit_rect(page);
    let hovered = apply_hover_at(&mut state, target.x + CLICK_OFFSET, target.y + CLICK_OFFSET);
    let after = render_state(page, &state);
    let body_pixel_diff = component_body_pixel_diff(page, &before, &after);
    let passed = hovered && body_pixel_diff > 0;
    scenario(
        page,
        "preview_hover",
        "hover",
        hovered,
        passed,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn scenario(
    page: &'static str,
    operation: &'static str,
    operation_kind: &'static str,
    clicked: bool,
    passed: bool,
    body_pixel_diff: usize,
    state: &StorybookWindowState,
) -> StorybookLiveInteractionScenario {
    StorybookLiveInteractionScenario {
        page,
        operation,
        operation_kind,
        clicked,
        passed,
        action: state.screen_state.last_action,
        event: state.screen_state.last_event,
        state: state.screen_state.state_label,
        checked: state.screen_state.is_checkbox_checked(),
        selected: state.screen_state.is_radio_selected(),
        body_pixel_diff,
        clipboard_text_len: state.clipboard_text.len(),
    }
}

pub(super) fn render_state(
    page: &'static str,
    state: &StorybookWindowState,
) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn component_body_pixel_diff(
    page: &str,
    before: &super::super::Canvas,
    after: &super::super::Canvas,
) -> usize {
    rect_pixel_diff(
        preview_detail::component_action_hit_rect(page),
        before,
        after,
    )
}
