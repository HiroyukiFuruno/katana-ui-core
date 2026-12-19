use super::dedicated_dod_form_input_live_text_area_geometry as geometry;

use super::{Canvas, ScenarioContext, VisualPalette, m};

#[cfg(test)]
pub(in crate::visual) use geometry::text_area_rect_for_state;

pub(super) use geometry::{
    AUTO_GROW_PRESET_INDEX, HORIZONTAL_SCROLL_PRESET_INDEX, HORIZONTAL_SCROLLBAR_PRESET_INDEX,
    RESIZE_PRESET_INDEX, TAB_BEHAVIOR_PRESET_INDEX, VERTICAL_SCROLL_PRESET_INDEX,
    VERTICAL_SCROLLBAR_PRESET_INDEX, text_area_status_rects_for_instance,
};

pub(in crate::visual) use geometry::{
    horizontal_scroll_enabled_for_instance, resize_enabled_for_instance,
    text_area_rect_for_instance, text_area_resize_delta_for_pointer,
    text_area_resize_grip_rect_for_instance, vertical_scroll_enabled_for_instance,
};

const SCROLLBAR_THUMB_X_OFFSET: usize = 5;

const SCROLLBAR_TRACK_SIZE: usize = 2;

const SCROLLBAR_THUMB_SIZE: usize = 4;

const RESIZE_GRIP_SIZE: usize = 10;

pub(super) fn draw_resize_grip(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    if !resize_enabled(scenario) {
        return;
    }
    let rect = geometry::text_area_rect_for_instance(
        x,
        y,
        scenario.screen_state,
        scenario.selected_instance_id,
    );
    let right = rect.right() - m::PX_4;
    let bottom = rect.bottom() - m::PX_4;
    for offset in [0, m::PX_4, m::PX_8] {
        canvas.fill_rect(
            right - offset,
            bottom - (RESIZE_GRIP_SIZE - offset),
            m::PX_2,
            m::PX_2,
            palette.accent,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{m, thumb_y};
    use crate::visual::render_context::ScenarioContext;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn live_vertical_scrollbar_uses_the_near_thumb_origin() {
        let state = StorybookScreenState::default();

        assert_eq!(
            m::PX_12,
            thumb_y(ScenarioContext::for_test("text-area", 0, &state))
        );
    }
}

#[path = "dedicated_dod_form_input_live_text_area_chrome/scrollbar_vertical_horizontal.rs"]
mod scrollbar_vertical_horizontal;
use scrollbar_vertical_horizontal::resize_enabled;
pub(super) use scrollbar_vertical_horizontal::{
    draw_horizontal_scrollbar, draw_vertical_scrollbar, horizontal_scroll_offset,
    vertical_scroll_offset,
};

#[cfg(test)]
use scrollbar_vertical_horizontal::thumb_y;
