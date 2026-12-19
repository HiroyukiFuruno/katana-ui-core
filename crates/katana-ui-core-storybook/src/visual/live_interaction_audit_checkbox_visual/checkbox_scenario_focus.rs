use super::{
    CHECKBOX_PAGE, CHECKED_PRESET_INDEX, Canvas, DISABLED_PRESET_INDEX, FOCUS_PRESET_INDEX,
    MIN_FOCUS_BORDER_PIXELS, PREVIEW_RIGHT_EDGE, StorybookLiveInteractionScenario, StorybookVisual,
    ThemeSnapshot, checkbox_disabled_controls_are_muted_scenario,
    checkbox_disabled_hover_is_muted_scenario, checkbox_modern_spacing_scenario,
    dedicated_dod_form_binary_choice_live, has_preview_text, page_state, palette, pixel_at,
    preview_detail, scenario,
};

pub(in super::super) fn scenarios(page: &'static str) -> Vec<StorybookLiveInteractionScenario> {
    if page != CHECKBOX_PAGE {
        return Vec::new();
    }
    vec![
        checkbox_focus_labels_visible_scenario(),
        checkbox_focus_single_active_row_scenario(),
        checkbox_focus_preset_state_consistency_scenario(),
        checkbox_checked_preset_state_consistency_scenario(),
        checkbox_disabled_preset_state_consistency_scenario(),
        checkbox_inspector_options_are_labeled_as_options_scenario(),
        checkbox_disabled_controls_are_muted_scenario(),
        checkbox_disabled_hover_is_muted_scenario(),
        checkbox_modern_spacing_scenario(),
    ]
}

pub(super) fn checkbox_focus_labels_visible_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(CHECKBOX_PAGE);
    state.select_preset(FOCUS_PRESET_INDEX);
    let focused = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, FOCUS_PRESET_INDEX, 0);
    let component = preview_detail::component_action_hit_rect(CHECKBOX_PAGE);
    let first_label =
        dedicated_dod_form_binary_choice_live::checkbox_label_rect(0, component.x, component.y);
    let second_label =
        dedicated_dod_form_binary_choice_live::checkbox_label_rect(1, component.x, component.y);
    let text_color = palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).text;
    let passed = count_color_in_rect(&focused, first_label, text_color) > 0
        && count_color_in_rect(&focused, second_label, text_color) > 0;
    scenario(
        CHECKBOX_PAGE,
        "checkbox_focus_labels_visible",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn checkbox_focus_single_active_row_scenario() -> StorybookLiveInteractionScenario {
    let mut state = page_state(CHECKBOX_PAGE);
    state.select_preset(FOCUS_PRESET_INDEX);
    let focused = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, FOCUS_PRESET_INDEX, 0);
    let component = preview_detail::component_action_hit_rect(CHECKBOX_PAGE);
    let first_row = dedicated_dod_form_binary_choice_live::row_rect(0, component.x, component.y);
    let second_row = dedicated_dod_form_binary_choice_live::row_rect(1, component.x, component.y);
    let accent = palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).accent;
    let passed = count_color_in_rect(&focused, first_row, accent) >= MIN_FOCUS_BORDER_PIXELS
        && count_color_in_rect(&focused, second_row, accent) == 0;
    scenario(
        CHECKBOX_PAGE,
        "checkbox_focus_single_active_row",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn checkbox_focus_preset_state_consistency_scenario() -> StorybookLiveInteractionScenario
{
    let mut state = page_state(CHECKBOX_PAGE);
    state.select_preset(FOCUS_PRESET_INDEX);
    let focused = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, FOCUS_PRESET_INDEX, 0);
    let passed = has_preview_text(&focused, "focused=true")
        && has_inspector_text(&focused, "screen: focused=true")
        && !has_preview_text(&focused, "before=false after=false")
        && !has_inspector_text(&focused, "screen: idle");
    scenario(
        CHECKBOX_PAGE,
        "checkbox_focus_preset_state_consistency",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn checkbox_checked_preset_state_consistency_scenario()
-> StorybookLiveInteractionScenario {
    let mut state = page_state(CHECKBOX_PAGE);
    state.select_preset(CHECKED_PRESET_INDEX);
    let checked = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, CHECKED_PRESET_INDEX, 0);
    let passed = has_preview_text(&checked, "checked=true")
        && has_inspector_text(&checked, "screen: checked=true")
        && !has_preview_text(&checked, "before=false after=false")
        && !has_inspector_text(&checked, "screen: idle");
    scenario(
        CHECKBOX_PAGE,
        "checkbox_checked_preset_state_consistency",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn checkbox_disabled_preset_state_consistency_scenario()
-> StorybookLiveInteractionScenario {
    let mut state = page_state(CHECKBOX_PAGE);
    state.select_preset(DISABLED_PRESET_INDEX);
    let disabled = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, DISABLED_PRESET_INDEX, 0);
    let passed = has_preview_text(&disabled, "disabled=true")
        && has_inspector_text(&disabled, "screen: disabled=true")
        && !has_inspector_text(&disabled, "screen: idle");
    scenario(
        CHECKBOX_PAGE,
        "checkbox_disabled_preset_state_consistency",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn checkbox_inspector_options_are_labeled_as_options_scenario()
-> StorybookLiveInteractionScenario {
    let state = page_state(CHECKBOX_PAGE);
    let unchecked = StorybookVisual.render_preset("dark", CHECKBOX_PAGE, 0, 0);
    let passed = !has_inspector_text(&unchecked, "disabled: false -> true")
        && has_inspector_text(&unchecked, "option.disabled: false -> true");
    scenario(
        CHECKBOX_PAGE,
        "checkbox_inspector_options_are_labeled",
        "visual",
        true,
        passed,
        0,
        &state,
    )
}

pub(super) fn count_color_in_rect(
    canvas: &Canvas,
    rect: crate::visual::layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    (rect.y..rect.bottom())
        .flat_map(|y| (rect.x..rect.right()).map(move |x| (x, y)))
        .filter(|(x, y)| pixel_at(canvas, *x, *y) == Some(color))
        .count()
}

pub(super) fn has_inspector_text(canvas: &Canvas, text: &str) -> bool {
    canvas
        .text_runs()
        .iter()
        .any(|run| run.text() == text && run.x() > PREVIEW_RIGHT_EDGE)
}
