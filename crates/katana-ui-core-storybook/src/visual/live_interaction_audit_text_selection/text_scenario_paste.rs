use super::{
    EMPTY_SELECTION_RECT, LayoutRect, StorybookLiveInteractionScenario,
    TEXT_AREA_PASTE_SELECTION_END, TEXT_AREA_PASTE_SELECTION_START, TEXT_INPUT_PASTE_SELECTION_END,
    TEXT_INPUT_PASTE_SELECTION_START, apply_text_paste_shortcut_for_audit,
    apply_text_selection_drag_for_audit, first_selectable_text_rect, page_state, render_state,
    scenario, selection_pixel_diff, text_keyboard_copy_scenario, text_zero_distance_drag_scenario,
};

pub(in crate::visual) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    let mut scenarios = match page {
        "text" => vec![
            text_drag_selection_scenario(page),
            text_keyboard_copy_scenario(page),
            text_keyboard_paste_scenario(page),
            text_zero_distance_drag_scenario(page),
        ],
        "text-input" | "text-area" => vec![text_keyboard_paste_scenario(page)],
        _ => Vec::new(),
    };
    scenarios.extend(super::super::live_interaction_audit_text_controls::scenarios(page));
    scenarios
}

pub(super) fn text_keyboard_paste_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    match page {
        "text-input" => text_input_paste_scenario(page),
        "text-area" => text_area_paste_scenario(page),
        "text" => non_editable_text_paste_scenario(page),
        _ => scenario(
            page,
            "text_keyboard_paste",
            "keyboard",
            false,
            false,
            0,
            &page_state(page),
        ),
    }
}

pub(super) fn text_input_paste_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    state.clipboard_text = "文".to_string();
    state
        .screen_state
        .register_text_input_focus_for("text-input.preview", "abcdef", false);
    state.screen_state.set_text_input_selection_for(
        "text-input.preview",
        TEXT_INPUT_PASTE_SELECTION_START,
        TEXT_INPUT_PASTE_SELECTION_END,
    );
    let pasted = apply_text_paste_shortcut_for_audit(&mut state);
    let passed = pasted
        && state.screen_state.text_input_value() == "a文ef"
        && state.screen_state.last_action == "text_input_paste"
        && state.screen_state.last_event == "clipboard_paste";
    scenario(
        page,
        "text_keyboard_paste",
        "keyboard",
        pasted,
        passed,
        0,
        &state,
    )
}

pub(super) fn text_area_paste_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    state.clipboard_text = "文".to_string();
    state
        .screen_state
        .register_text_area_focus_for("text-area.preview", false, false);
    state
        .screen_state
        .set_text_area_value_for("text-area.preview", "A日🔷b");
    state.screen_state.set_text_area_selection_for(
        "text-area.preview",
        TEXT_AREA_PASTE_SELECTION_START,
        TEXT_AREA_PASTE_SELECTION_END,
    );
    let pasted = apply_text_paste_shortcut_for_audit(&mut state);
    let passed = pasted
        && state.screen_state.text_area_value() == "A文b"
        && state.screen_state.last_action == "text_area_paste"
        && state.screen_state.last_event == "clipboard_paste";
    scenario(
        page,
        "text_keyboard_paste",
        "keyboard",
        pasted,
        passed,
        0,
        &state,
    )
}

pub(super) fn non_editable_text_paste_scenario(
    page: &'static str,
) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    state.clipboard_text = "文".to_string();
    let pasted = apply_text_paste_shortcut_for_audit(&mut state);
    let passed = !pasted
        && state.screen_state.last_action == "none"
        && state.screen_state.last_event == "none";
    state.clipboard_text.clear();
    scenario(
        page,
        "text_keyboard_paste",
        "keyboard",
        pasted,
        passed,
        0,
        &state,
    )
}

pub(super) fn text_drag_selection_scenario(page: &'static str) -> StorybookLiveInteractionScenario {
    let mut state = page_state(page);
    let before = render_state(page, &state);
    let frame = before.clone();
    let rect = selectable_text_rect(page, &frame);
    let dragged = apply_text_selection_drag_for_audit(
        &mut state,
        &frame,
        (rect.x, rect.y),
        (rect.right(), rect.bottom()),
    );
    let passed = dragged
        && state.text_selection_start == Some((rect.x, rect.y))
        && state.text_selection_end == Some((rect.right(), rect.bottom()));
    let after = render_text_selection_state(page, &state);
    let body_pixel_diff = selection_pixel_diff(page, &before, &after);
    scenario(
        page,
        "text_drag_selection",
        "drag",
        dragged,
        passed && body_pixel_diff > 0,
        body_pixel_diff,
        &state,
    )
}

pub(super) fn selectable_text_rect(
    page: &'static str,
    frame: &super::super::super::Canvas,
) -> LayoutRect {
    first_selectable_text_rect(page, frame).unwrap_or(EMPTY_SELECTION_RECT)
}

pub(super) fn render_text_selection_state(
    page: &'static str,
    state: &super::super::StorybookWindowState,
) -> super::super::super::Canvas {
    let mut frame = render_state(page, state);
    let colors = super::super::super::palette::VisualPalette::from_theme(
        &katana_ui_core::theme::ThemeSnapshot::dark(),
    );
    super::super::super::text_selection_overlay::draw_text_selection_highlight(
        &mut frame,
        state.text_selection_start,
        state.text_selection_end,
        colors.selection,
    );
    frame
}
