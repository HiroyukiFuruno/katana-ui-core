use super::canvas::Canvas;

use super::dedicated_dod_common as common;

use super::dedicated_tabs_context_menu;

use super::dedicated_tabs_controls;

use super::dedicated_tabs_layout;

use super::dedicated_tabs_metrics::control_rects;

use super::dedicated_tabs_strip;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::screen_state_tabs::{TabsScreenAction, TabsScreenState};

use super::text::TextRenderer;

pub(super) fn control_at(
    origin_x: usize,
    origin_y: usize,
    x: usize,
    y: usize,
) -> Option<TabsScreenAction> {
    for (action, rect) in control_rects(origin_x, origin_y) {
        if rect.contains(x, y) {
            return Some(action);
        }
    }
    None
}

#[cfg(test)]
pub(super) fn control_rect_for_test(
    action: TabsScreenAction,
) -> Option<super::layout_metrics::LayoutRect> {
    control_rects(0, 0)
        .into_iter()
        .find(|(candidate, _)| *candidate == action)
        .map(|(_, rect)| rect)
}

#[cfg(test)]
pub(super) fn strip_rect_for_test() -> common::Rect {
    super::dedicated_tabs_metrics::rect_to_common(super::layout_metrics::LayoutRect::new(
        super::dedicated_tabs_metrics::STRIP_X,
        super::dedicated_tabs_metrics::STRIP_Y,
        super::dedicated_tabs_metrics::STRIP_WIDTH,
        super::dedicated_tabs_metrics::STRIP_HEIGHT,
    ))
}

#[cfg(test)]
pub(super) fn measured_item_ids_for_test(state: &TabsScreenState) -> Vec<String> {
    super::dedicated_tabs_scroll::measured_item_ids_for_test(state)
}

#[path = "dedicated_tabs/at_hit_rect.rs"]
mod at_hit_rect;
pub(super) use at_hit_rect::{
    context_menu_command_at, group_hit_at, pin_icon_hit_at, strip_hit_at, tab_hit_at, tabs,
};
#[cfg(test)]
pub(super) use at_hit_rect::{
    context_menu_labels_for_test, context_menu_rect_for_test, group_rect_for_test,
    layout_item_ids_for_test, pin_icon_rect_for_test, scroll_x_for_test, tab_ids_for_test,
    tab_rect_for_test,
};
