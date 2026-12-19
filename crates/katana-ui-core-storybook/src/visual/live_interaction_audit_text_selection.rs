use super::{
    StorybookLiveInteractionScenario, component_body_pixel_diff, page_state, render_state, scenario,
};

use crate::visual::layout_metrics::LayoutRect;

use crate::visual::preview_detail;

use crate::visual::window_interaction::{
    apply_text_copy_shortcut_for_audit, apply_text_paste_shortcut_for_audit,
    apply_text_selection_drag_for_audit,
};

const TEXT_INPUT_PASTE_SELECTION_START: usize = 1;

const TEXT_INPUT_PASTE_SELECTION_END: usize = 4;

const TEXT_AREA_PASTE_SELECTION_START: usize = 1;

const TEXT_AREA_PASTE_SELECTION_END: usize = 3;

const EMPTY_SELECTION_RECT: LayoutRect = LayoutRect {
    x: 0,
    y: 0,
    width: 0,
    height: 0,
};

fn text_keyboard_copy_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let frame = render_state(page, &state);
    let rect = selectable_text_rect(page, &frame);
    let dragged = apply_text_selection_drag_for_audit(
        &mut state,
        &frame,
        (rect.x, rect.y),
        (rect.right(), rect.bottom()),
    );
    let copied = dragged && apply_text_copy_shortcut_for_audit(&mut state, &frame);
    let passed = copied && !state.clipboard_text.trim().is_empty();
    scenario(
        page,
        "text_keyboard_copy",
        "keyboard",
        copied,
        passed,
        0,
        &state,
    )
}

fn text_zero_distance_drag_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let before = render_state(page, &state);
    let frame = before.clone();
    let rect = selectable_text_rect(page, &frame);
    let dragged =
        apply_text_selection_drag_for_audit(&mut state, &frame, (rect.x, rect.y), (rect.x, rect.y));
    let copied = apply_text_copy_shortcut_for_audit(&mut state, &frame);
    let after = render_text_selection_state(page, &state);
    let body_pixel_diff = selection_pixel_diff(page, &before, &after);
    let passed = !dragged
        && !copied
        && state.text_selection_start == Some((rect.x, rect.y))
        && state.text_selection_end.is_none()
        && state.screen_state.last_action == "none"
        && state.screen_state.last_event == "none"
        && state.clipboard_text.is_empty()
        && body_pixel_diff == 0;
    scenario(
        page,
        "text_zero_distance_drag_no_selection",
        "drag",
        dragged,
        passed,
        body_pixel_diff,
        &state,
    )
}

fn first_selectable_text_rect(
    page: &'static str,
    frame: &super::super::Canvas,
) -> Option<LayoutRect> {
    let body = preview_detail::component_action_hit_rect(page);
    frame
        .text_runs()
        .iter()
        .find(|run| {
            let rect = run.rect();
            !run.text().trim().is_empty()
                && rect.width > 0
                && rect.height > 0
                && rect_overlaps(body, rect)
        })
        .map(|run| run.rect())
        .or_else(|| {
            frame
                .text_runs()
                .iter()
                .find(|run| {
                    let rect = run.rect();
                    !run.text().trim().is_empty() && rect.width > 0 && rect.height > 0
                })
                .map(|run| run.rect())
        })
}

fn rect_overlaps(a: LayoutRect, b: LayoutRect) -> bool {
    a.x < b.right() && a.right() > b.x && a.y < b.bottom() && a.bottom() > b.y
}

fn selection_pixel_diff(
    page: &'static str,
    before: &super::super::Canvas,
    after: &super::super::Canvas,
) -> usize {
    let component_diff = component_body_pixel_diff(page, before, after);
    if component_diff > 0 {
        return component_diff;
    }
    before
        .pixels()
        .iter()
        .zip(after.pixels())
        .filter(|(before, after)| before != after)
        .count()
}

#[cfg(test)]
#[path = "live_interaction_audit_text_selection/tests.rs"]
mod tests;

#[path = "live_interaction_audit_text_selection/text_scenario_paste.rs"]
mod text_scenario_paste;
pub(in crate::visual) use text_scenario_paste::scenarios;
use text_scenario_paste::{render_text_selection_state, selectable_text_rect};

#[cfg(test)]
use text_scenario_paste::text_keyboard_paste_scenario;
