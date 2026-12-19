use crate::visual::dedicated_dod_form_input_live as input_live;

use crate::visual::layout_metrics::MAX_SCROLL_Y;

use crate::visual::panel_scroll_state::{self, PanelScrollRegion};

use crate::visual::panel_scrollbars;

use super::StorybookWindowState;

use super::panel_scroll_drag::PanelScrollDragTarget;

#[path = "scroll_operation/scroll_hit.rs"]
mod scroll_hit;

#[path = "scroll_operation/scroll_limits.rs"]
mod scroll_limits;

fn apply_text_area_scroll(state: &mut StorybookWindowState, delta_y: f32) -> bool {
    let instance =
        super::component_instance_id_for_page(state.selected_page, state.selected_instance_id);
    let vertical = state.screen_state.scroll_text_area_vertical_for(
        instance,
        delta_y,
        input_live::text_area_vertical_scroll_enabled_for_instance(
            state.preset_index,
            &state.screen_state,
            instance,
        ),
        input_live::text_area_vertical_scroll_max_offset_for_instance(
            state.preset_index,
            &state.screen_state,
            instance,
        ),
    );
    vertical
        || state.screen_state.scroll_text_area_horizontal_for(
            instance,
            delta_y,
            input_live::text_area_horizontal_scroll_enabled_for_instance(
                state.preset_index,
                &state.screen_state,
                instance,
            ),
            input_live::text_area_horizontal_scroll_max_offset_for_instance(
                state.preset_index,
                &state.screen_state,
                instance,
            ),
        )
}

fn component_at(state: &StorybookWindowState, page: &str, x: usize, y: usize) -> bool {
    state.selected_page == page
        && crate::visual::preview_detail::component_action_hit_rect(page).contains(x, y)
}

#[cfg(test)]
mod coverage_tests {
    use super::{StorybookWindowState, apply_specialized_component_scroll};
    use crate::visual::preview_detail;

    #[test]
    fn specialized_scroll_rejects_an_unsupported_page_inside_its_component_bounds() {
        let mut state = StorybookWindowState {
            selected_page: "badge",
            ..StorybookWindowState::default()
        };
        let component = preview_detail::component_action_hit_rect("badge");

        assert!(!apply_specialized_component_scroll(
            &mut state,
            component.x + component.width / 2,
            component.y + component.height / 2,
        ));
    }
}

pub(super) fn apply_scrollbar_drag(
    state: &mut StorybookWindowState,
    region: PanelScrollRegion,
    y: usize,
) -> bool {
    let mut changed = scroll_limits::clamp_vertical_offset(state, region);
    let next = panel_scrollbars::offset_from_drag_for(
        region,
        y,
        state.selected_page,
        state.tree_expansion,
    );
    changed |= state.panel_scroll.set_drag_offset_with_max(
        region,
        next,
        scroll_limits::max_scroll_y(state, region),
    );
    if region == PanelScrollRegion::Root {
        state.scroll_y = state.panel_scroll.root_y.min(MAX_SCROLL_Y);
    }
    changed
}

pub(super) fn apply_scrollbar_drag_target(
    state: &mut StorybookWindowState,
    target: PanelScrollDragTarget,
    _x: usize,
    y: usize,
) -> bool {
    match target {
        PanelScrollDragTarget::Vertical(region) => apply_scrollbar_drag(state, region, y),
    }
}

#[cfg(test)]
pub(super) fn apply_horizontal_scrollbar_drag(
    state: &mut StorybookWindowState,
    region: PanelScrollRegion,
    x: usize,
) -> bool {
    let mut changed = scroll_limits::clamp_horizontal_offset(state, region);
    let next = panel_scrollbars::horizontal_offset_from_drag_for(
        region,
        x,
        state.selected_page,
        state.tree_expansion,
    );
    changed |= state.panel_scroll.set_drag_offset_x_with_max(
        region,
        next,
        scroll_limits::max_scroll_x(state, region),
    );
    changed
}

#[cfg(test)]
#[path = "scroll_operation/tests.rs"]
mod tests;

#[path = "scroll_operation/apply_scroll_delta.rs"]
mod apply_scroll_delta;
pub(super) use apply_scroll_delta::{
    apply_scroll_delta, apply_scroll_delta_at, apply_scroll_delta_x_at,
};

#[cfg(test)]
use apply_scroll_delta::apply_specialized_component_scroll;
