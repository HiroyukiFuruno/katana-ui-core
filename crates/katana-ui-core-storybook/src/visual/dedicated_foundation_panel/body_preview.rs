use crate::visual::canvas::Canvas;

use crate::visual::dedicated_dod_common::Rect;

use crate::visual::dedicated_dod_metrics as m;

use crate::visual::palette::VisualPalette;

use crate::visual::panel_screen_state::PanelChildKey;

use crate::visual::render_context::ScenarioContext;

use crate::visual::text::TextRenderer;

use super::super::super::model::{
    HORIZONTAL_PRESET_INDEX, NESTED_PRESET_INDEX, SCROLLBAR_PRESET_INDEX, VERTICAL_PRESET_INDEX,
};

const VERTICAL_ROW_COUNT: usize = 8;

const HORIZONTAL_CARD_COUNT: usize = 5;

const EVEN_ROW_DIVISOR: usize = 2;

const EVEN_ROW_REMAINDER: usize = 0;

const LABEL_X_OFFSET: usize = m::PX_12;

const VERTICAL_LABEL_Y_OFFSET: usize = m::PX_96;

const HORIZONTAL_LABEL_Y_OFFSET: usize = m::PX_84;

const TOGGLE_PANEL_X_OFFSET: usize = m::PX_10;

const TOGGLE_PANEL_Y_OFFSET: usize = m::PX_14;

const TOGGLE_PANEL_WIDTH_INSET: usize = m::PX_26;

const TOGGLE_PANEL_HEIGHT: usize = m::PX_58;

const TOGGLE_KNOB_VISIBLE_X_OFFSET: usize = 102;

const TOGGLE_KNOB_HIDDEN_X_OFFSET: usize = m::PX_28;

const TOGGLE_KNOB_Y_OFFSET: usize = m::PX_28;

const TOGGLE_KNOB_WIDTH: usize = m::PX_52;

const TOGGLE_KNOB_HEIGHT: usize = m::PX_20;

const TOGGLE_KNOB_RADIUS: usize = m::PX_4;

const NESTED_LABEL_Y_OFFSET: usize = m::PX_92;

fn draw_nested(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    clip: Rect,
) {
    let active = scenario.screen_state.panel.active_panel;
    for (index, panel) in [
        PanelChildKey::Navigation,
        PanelChildKey::Preview,
        PanelChildKey::Details,
    ]
    .into_iter()
    .enumerate()
    {
        let state = scenario.screen_state.panel.child(panel);
        let panel_x = clip.x + m::PX_10 + index * m::PX_80;
        let panel_y = clip.y + m::PX_16 + (state.scroll_y as usize % m::PX_18);
        canvas.fill_rect(panel_x, panel_y, m::PX_66, m::PX_52, palette.panel);
        canvas.stroke_rect(
            panel_x,
            panel_y,
            m::PX_66,
            m::PX_52,
            if panel == active {
                palette.accent
            } else {
                palette.border
            },
        );
        canvas.fill_rect(
            panel_x + m::PX_8,
            panel_y + m::PX_12,
            m::PX_38,
            m::PX_6,
            palette.accent,
        );
    }
    text.draw(
        canvas,
        "child panels keep independent offsets",
        clip.x + LABEL_X_OFFSET,
        clip.y + NESTED_LABEL_Y_OFFSET,
        m::FONT_8,
        palette.muted,
    );
}

#[path = "body_preview/draw.rs"]
mod draw;
pub(super) use draw::draw;
