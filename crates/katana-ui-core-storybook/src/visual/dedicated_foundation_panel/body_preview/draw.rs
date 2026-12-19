use super::{
    Canvas, EVEN_ROW_DIVISOR, EVEN_ROW_REMAINDER, HORIZONTAL_CARD_COUNT, HORIZONTAL_LABEL_Y_OFFSET,
    HORIZONTAL_PRESET_INDEX, LABEL_X_OFFSET, NESTED_PRESET_INDEX, PanelChildKey, Rect,
    SCROLLBAR_PRESET_INDEX, ScenarioContext, TOGGLE_KNOB_HEIGHT, TOGGLE_KNOB_HIDDEN_X_OFFSET,
    TOGGLE_KNOB_RADIUS, TOGGLE_KNOB_VISIBLE_X_OFFSET, TOGGLE_KNOB_WIDTH, TOGGLE_KNOB_Y_OFFSET,
    TOGGLE_PANEL_HEIGHT, TOGGLE_PANEL_WIDTH_INSET, TOGGLE_PANEL_X_OFFSET, TOGGLE_PANEL_Y_OFFSET,
    TextRenderer, VERTICAL_LABEL_Y_OFFSET, VERTICAL_PRESET_INDEX, VERTICAL_ROW_COUNT,
    VisualPalette, draw_nested, m,
};

pub(in super::super) fn draw(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    clip: Rect,
) {
    canvas.fill_rect(clip.x, clip.y, clip.width, clip.height, palette.surface);
    match scenario.preset_index {
        VERTICAL_PRESET_INDEX => draw_vertical(canvas, text, palette, scenario, clip),
        HORIZONTAL_PRESET_INDEX => draw_horizontal(canvas, text, palette, scenario, clip),
        SCROLLBAR_PRESET_INDEX => draw_toggle(canvas, text, palette, scenario, clip),
        NESTED_PRESET_INDEX => draw_nested(canvas, text, palette, scenario, clip),
        _ => draw_vertical(canvas, text, palette, scenario, clip),
    }
}

pub(super) fn draw_vertical(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    clip: Rect,
) {
    let state = scenario.screen_state.panel.child(PanelChildKey::Preview);
    let offset = (state.scroll_y as usize) % m::PX_96;
    for index in 0..VERTICAL_ROW_COUNT {
        let row_y = (clip.y + m::PX_8 + index * m::PX_32).saturating_sub(offset);
        let color = if index % EVEN_ROW_DIVISOR == EVEN_ROW_REMAINDER {
            palette.panel
        } else {
            palette.code_background
        };
        canvas.fill_rect(
            clip.x + m::PX_10,
            row_y,
            clip.width - m::PX_28,
            m::PX_22,
            color,
        );
        canvas.fill_rect(
            clip.x + m::PX_18,
            row_y + m::PX_6,
            m::PX_56,
            m::PX_6,
            palette.accent,
        );
    }
    text.draw(
        canvas,
        "viewport clips vertical content",
        clip.x + LABEL_X_OFFSET,
        clip.y + VERTICAL_LABEL_Y_OFFSET,
        m::FONT_8,
        palette.muted,
    );
}

pub(super) fn draw_horizontal(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    clip: Rect,
) {
    let state = scenario.screen_state.panel.child(PanelChildKey::Preview);
    let offset = (state.scroll_x as usize) % m::PX_180;
    let track_x = (clip.x + m::PX_10).saturating_sub(offset);
    canvas.fill_rect(
        track_x,
        clip.y + m::PX_12,
        clip.width + m::PX_180,
        m::PX_52,
        palette.accent,
    );
    for index in 0..HORIZONTAL_CARD_COUNT {
        canvas.fill_rect(
            track_x + m::PX_18 + index * m::PX_72,
            clip.y + m::PX_24,
            m::PX_52,
            m::PX_26,
            palette.panel,
        );
    }
    text.draw(
        canvas,
        "wide surface is clipped inside preview",
        clip.x + LABEL_X_OFFSET,
        clip.y + HORIZONTAL_LABEL_Y_OFFSET,
        m::FONT_8,
        palette.muted,
    );
}

pub(super) fn draw_toggle(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    clip: Rect,
) {
    let active = scenario.screen_state.panel.active_panel;
    let visible = scenario.screen_state.panel.child(active).scrollbar_visible;
    canvas.fill_rect(
        clip.x + TOGGLE_PANEL_X_OFFSET,
        clip.y + TOGGLE_PANEL_Y_OFFSET,
        clip.width - TOGGLE_PANEL_WIDTH_INSET,
        TOGGLE_PANEL_HEIGHT,
        palette.code_background,
    );
    canvas.stroke_rect(
        clip.x + TOGGLE_PANEL_X_OFFSET,
        clip.y + TOGGLE_PANEL_Y_OFFSET,
        clip.width - TOGGLE_PANEL_WIDTH_INSET,
        TOGGLE_PANEL_HEIGHT,
        palette.border,
    );
    let knob_x = if visible {
        clip.x + TOGGLE_KNOB_VISIBLE_X_OFFSET
    } else {
        clip.x + TOGGLE_KNOB_HIDDEN_X_OFFSET
    };
    canvas.fill_round_rect(
        knob_x,
        clip.y + TOGGLE_KNOB_Y_OFFSET,
        TOGGLE_KNOB_WIDTH,
        TOGGLE_KNOB_HEIGHT,
        TOGGLE_KNOB_RADIUS,
        palette.accent,
    );
    text.draw(
        canvas,
        if visible {
            "scrollbar on"
        } else {
            "scrollbar off"
        },
        clip.x + m::PX_18,
        clip.y + HORIZONTAL_LABEL_Y_OFFSET,
        m::FONT_8,
        palette.muted,
    );
}
