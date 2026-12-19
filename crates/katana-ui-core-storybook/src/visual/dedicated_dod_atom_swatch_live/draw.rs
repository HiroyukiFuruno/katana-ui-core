use super::{
    Canvas, DISABLED_BORDER, DISABLED_PRESET_INDEX, SELECT_PRESET_INDEX, SELECTED_INDEX,
    STATUS_GAP, STATUS_HEIGHT, STATUS_WIDTH, STATUS_X, STATUS_Y, SWATCH_COUNT, SWATCH_GAP,
    SWATCH_RING_OFFSET, SWATCH_SIZE, SWATCH_X, SWATCH_Y, ScenarioContext, TEXT_X, TEXT_Y,
    THEME_PRESET_INDEX, TextRenderer, VisualPalette, common, event_label, m, state_label,
};
#[cfg(test)]
use crate::visual::dedicated_dod_atom_swatch_live::ColorSwatchSnapshot;

pub(in super::super) fn draw(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::frame(canvas, text, palette, x, y, "ColorSwatch palette");
    draw_grid(canvas, palette, scenario, x, y);
    draw_status(canvas, text, palette, scenario, x, y);
}

pub(super) fn draw_grid(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let selected_index = if selected_visible(scenario) {
        SELECTED_INDEX
    } else {
        m::PX_0
    };
    for (index, color) in colors(palette).into_iter().enumerate() {
        let swatch_x = x + SWATCH_X + index * (SWATCH_SIZE + SWATCH_GAP);
        if index == selected_index {
            canvas.stroke_rect(
                swatch_x - SWATCH_RING_OFFSET,
                y + SWATCH_Y - SWATCH_RING_OFFSET,
                SWATCH_SIZE + SWATCH_RING_OFFSET + SWATCH_RING_OFFSET,
                SWATCH_SIZE + SWATCH_RING_OFFSET + SWATCH_RING_OFFSET,
                ring_color(palette, scenario),
            );
        }
        canvas.fill_rect(swatch_x, y + SWATCH_Y, SWATCH_SIZE, SWATCH_SIZE, color);
    }
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        canvas.fill_rect(
            x + SWATCH_X + SWATCH_COUNT * (SWATCH_SIZE + SWATCH_GAP),
            y + SWATCH_Y,
            SWATCH_SIZE,
            SWATCH_SIZE,
            palette.panel,
        );
    }
    canvas.stroke_rect(
        x + SWATCH_X + SWATCH_COUNT * (SWATCH_SIZE + SWATCH_GAP),
        y + SWATCH_Y,
        SWATCH_SIZE,
        SWATCH_SIZE,
        DISABLED_BORDER,
    );
}

pub(super) fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let rows = [
        action_label(scenario),
        event_label(scenario),
        state_label(scenario),
    ];
    for (index, row) in rows.into_iter().enumerate() {
        let row_x = x + STATUS_X + index * (STATUS_WIDTH + STATUS_GAP);
        canvas.fill_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        );
        canvas.stroke_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.border,
        );
        text.draw(
            canvas,
            row,
            row_x + TEXT_X,
            y + STATUS_Y + TEXT_Y,
            m::FONT_8,
            palette.muted,
        );
    }
}

pub(super) fn colors(palette: &VisualPalette) -> [u32; SWATCH_COUNT] {
    [
        palette.accent,
        common::SUCCESS,
        common::WARN,
        common::DANGER,
        common::PURPLE,
    ]
}

#[cfg(test)]
pub(in super::super) fn swatches_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [ColorSwatchSnapshot; SWATCH_COUNT] {
    let selected_index = if selected_visible(scenario) {
        SELECTED_INDEX
    } else {
        m::PX_0
    };
    let fills = colors(palette);
    std::array::from_fn(|index| ColorSwatchSnapshot {
        rect: common::Rect::new(
            SWATCH_X + index * (SWATCH_SIZE + SWATCH_GAP),
            SWATCH_Y,
            SWATCH_SIZE,
            SWATCH_SIZE,
        ),
        fill: fills[index],
        selected: index == selected_index,
        ring: ring_color(palette, scenario),
    })
}

pub(super) fn selected_visible(scenario: ScenarioContext<'_>) -> bool {
    scenario.screen_state.has_widget_action()
        || scenario.screen_state.has_settings_override()
        || matches!(
            scenario.preset_index,
            SELECT_PRESET_INDEX | THEME_PRESET_INDEX
        )
}

pub(super) fn ring_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == THEME_PRESET_INDEX {
        return palette.accent;
    }
    common::WARN
}

pub(super) fn action_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.last_action == "none" {
        return "action ready";
    }
    scenario.screen_state.last_action
}
