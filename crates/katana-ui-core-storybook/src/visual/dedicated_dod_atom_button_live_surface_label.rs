use super::{
    BASIC_PRESET_INDEX, BUTTON_LABEL_ICON_OFFSET, BUTTON_LABEL_SIZE, BUTTON_PADDING_X,
    CLASSIC_PRESET_INDEX, ICON_ONLY_SIZE, ICON_SIZE,
};

use crate::visual::canvas::Canvas;

use crate::visual::dedicated_dod_atom_button_live::ButtonLiveKind;

use crate::visual::dedicated_dod_common::{self as common, Rect};

use crate::visual::dedicated_dod_metrics as metrics;

use crate::visual::palette::VisualPalette;

use crate::visual::render_context::ScenarioContext;

use crate::visual::text::{TextRenderer, TextVerticalBox};

fn draw_center_icon(canvas: &mut Canvas, rect: Rect, color: u32) {
    common::cross_icon(
        canvas,
        rect.x + (rect.width - ICON_ONLY_SIZE) / metrics::PX_2,
        rect.y + (rect.height - ICON_ONLY_SIZE) / metrics::PX_2,
        ICON_ONLY_SIZE,
        color,
    );
}

fn draw_external_svg_marker(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    rect: Rect,
) {
    if !scenario.screen_state.button_options.external_svg_source {
        return;
    }
    canvas.stroke_rect(
        rect.x + metrics::PX_8,
        rect.y + metrics::PX_8,
        rect.width.saturating_sub(metrics::PX_16),
        rect.height.saturating_sub(metrics::PX_16),
        palette.background,
    );
}

fn centered_label_x(
    rect: Rect,
    label_width: usize,
    scenario: ScenarioContext<'_>,
    icon: bool,
) -> usize {
    let icon_offset = if icon && !scenario.screen_state.button_options.icon_trailing() {
        BUTTON_LABEL_ICON_OFFSET
    } else {
        metrics::PX_0
    };
    rect.x + icon_offset + (rect.width.saturating_sub(label_width + icon_offset)) / metrics::PX_2
}

#[cfg(test)]
pub(in crate::visual) fn centered_label_x_for_test(
    rect: Rect,
    label_width: usize,
    scenario: ScenarioContext<'_>,
    icon: bool,
) -> usize {
    centered_label_x(rect, label_width, scenario, icon)
}

#[path = "dedicated_dod_atom_button_live_surface_label/label_draw_button.rs"]
mod label_draw_button;
pub(in crate::visual) use label_draw_button::{draw_button_label, measure_button_label_width};
