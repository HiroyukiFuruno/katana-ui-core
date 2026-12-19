use super::{
    Canvas, HORIZONTAL_SCROLL_PRESET_INDEX, HORIZONTAL_SCROLLBAR_PRESET_INDEX,
    SCROLLBAR_THUMB_SIZE, SCROLLBAR_THUMB_X_OFFSET, SCROLLBAR_TRACK_SIZE, ScenarioContext,
    VERTICAL_SCROLLBAR_PRESET_INDEX, VisualPalette, geometry, m,
};

pub(in super::super) fn draw_vertical_scrollbar(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if !vertical_scrollbar_visible(scenario) {
        return;
    }
    let rect = geometry::text_area_rect_for_instance(
        x,
        y,
        scenario.screen_state,
        scenario.selected_instance_id,
    );
    canvas.fill_rect(
        rect.right() - m::PX_4,
        rect.y + m::PX_8,
        SCROLLBAR_TRACK_SIZE,
        rect.height - m::PX_16,
        palette.panel,
    );
    canvas.fill_rect(
        rect.right() - SCROLLBAR_THUMB_X_OFFSET,
        rect.y + thumb_y(scenario),
        SCROLLBAR_THUMB_SIZE,
        m::PX_24,
        palette.accent,
    );
}

pub(in super::super) fn draw_horizontal_scrollbar(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if !horizontal_scrollbar_visible(scenario) {
        return;
    }
    let rect = geometry::text_area_rect_for_instance(
        x,
        y,
        scenario.screen_state,
        scenario.selected_instance_id,
    );
    canvas.fill_rect(
        rect.x + m::PX_8,
        rect.bottom() - m::PX_4,
        rect.width - m::PX_16,
        SCROLLBAR_TRACK_SIZE,
        palette.panel,
    );
    canvas.fill_rect(
        rect.x + m::PX_12,
        rect.bottom() - SCROLLBAR_THUMB_SIZE,
        m::PX_36,
        SCROLLBAR_THUMB_SIZE,
        palette.accent,
    );
}

pub(in super::super) fn horizontal_scroll_offset(scenario: ScenarioContext<'_>) -> usize {
    if scenario
        .screen_state
        .text_area_wrap_enabled_for(scenario.selected_instance_id)
        && !matches!(
            scenario.preset_index,
            HORIZONTAL_SCROLL_PRESET_INDEX | HORIZONTAL_SCROLLBAR_PRESET_INDEX
        )
    {
        return 0;
    }
    scenario
        .screen_state
        .text_area_scroll_x_offset_for(scenario.selected_instance_id)
}

pub(in super::super) fn vertical_scroll_offset(scenario: ScenarioContext<'_>) -> usize {
    if vertical_scroll_enabled(scenario) {
        return scenario
            .screen_state
            .text_area_scroll_offset_for(scenario.selected_instance_id);
    }
    0
}

pub(in super::super) fn vertical_scroll_enabled(scenario: ScenarioContext<'_>) -> bool {
    geometry::vertical_scroll_enabled_for_instance(
        scenario.preset_index,
        scenario.screen_state,
        scenario.selected_instance_id,
    )
}

pub(in super::super) fn horizontal_scroll_enabled(scenario: ScenarioContext<'_>) -> bool {
    geometry::horizontal_scroll_enabled_for_instance(
        scenario.preset_index,
        scenario.screen_state,
        scenario.selected_instance_id,
    )
}

pub(super) fn resize_enabled(scenario: ScenarioContext<'_>) -> bool {
    geometry::resize_enabled_for_instance(
        scenario.preset_index,
        scenario.screen_state,
        scenario.selected_instance_id,
    )
}

pub(super) fn vertical_scrollbar_visible(scenario: ScenarioContext<'_>) -> bool {
    vertical_scroll_enabled(scenario)
        && (scenario
            .screen_state
            .text_area_vertical_scrollbar_visible_for(scenario.selected_instance_id)
            || scenario.preset_index == VERTICAL_SCROLLBAR_PRESET_INDEX)
}

pub(super) fn horizontal_scrollbar_visible(scenario: ScenarioContext<'_>) -> bool {
    horizontal_scroll_enabled(scenario)
        && (scenario
            .screen_state
            .text_area_horizontal_scrollbar_visible_for(scenario.selected_instance_id)
            || scenario.preset_index == HORIZONTAL_SCROLLBAR_PRESET_INDEX)
}

pub(super) fn thumb_y(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == VERTICAL_SCROLLBAR_PRESET_INDEX {
        return m::PX_34;
    }
    m::PX_12
}
