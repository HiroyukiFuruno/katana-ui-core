use super::{INNER_STROKE_INSET, INNER_STROKE_REDUCTION, SHADOW_OFFSET};

use crate::visual::button_options::{
    StorybookButtonCommandMode, StorybookButtonTabIndex, StorybookButtonZIndex,
};

use crate::visual::canvas::Canvas;

use crate::visual::dedicated_dod_common::Rect;

use crate::visual::dedicated_dod_metrics as m;

use crate::visual::palette::VisualPalette;

use crate::visual::render_context::ScenarioContext;

pub(super) fn draw_z_index_marker(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    rect: Rect,
) {
    let inset = match scenario.screen_state.button_options.z_index {
        StorybookButtonZIndex::Raised => m::PX_6,
        StorybookButtonZIndex::Overlay => m::PX_10,
        StorybookButtonZIndex::Auto => return,
    };
    canvas.fill_rect(
        rect.x + inset,
        rect.y + rect.height.saturating_sub(m::PX_6),
        rect.width.saturating_sub(inset * m::PX_2),
        m::PX_2,
        palette.background,
    );
    canvas.fill_rect(
        rect.x + rect.width.saturating_sub(m::PX_6),
        rect.y + inset,
        m::PX_2,
        rect.height.saturating_sub(inset * m::PX_2),
        palette.background,
    );
}

pub(super) fn draw_z_index_shadow(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    rect: Rect,
    z_index: StorybookButtonZIndex,
) {
    let offset = match z_index {
        StorybookButtonZIndex::Raised => SHADOW_OFFSET,
        StorybookButtonZIndex::Overlay => SHADOW_OFFSET * m::PX_2,
        StorybookButtonZIndex::Auto => return,
    };
    canvas.fill_rect(
        rect.x + offset,
        rect.y + offset,
        rect.width,
        rect.height,
        palette.code_background,
    );
}

#[cfg(test)]
#[path = "dedicated_dod_atom_button_live_surface_common_props/tests.rs"]
mod tests;

#[path = "dedicated_dod_atom_button_live_surface_common_props/draw_marker.rs"]
mod draw_marker;
pub(super) use draw_marker::{
    draw_command_marker, draw_focus_ring, draw_focusability_marker, draw_hover_border,
    draw_icon_position_marker, draw_invisible_placeholder, draw_keyboard_activation_marker,
    draw_setting_outline, draw_tab_index_marker,
};
