use crate::visual::layout_metrics::LayoutRect;

use crate::visual::layout_metrics::PREVIEW_X;

use crate::visual::{
    canvas::Canvas,
    dedicated_dod_atom_buttons, dedicated_dod_layout_scroll_area,
    panel_scroll_state::{self, PanelScrollRegion},
    render_context::{RenderContext, ScenarioContext},
};

const TEXT_BUTTON_REL_X: usize = 16;

const TEXT_BUTTON_REL_Y: usize = 50;

const BUTTON_WIDTH: usize = 106;

const TEXT_BUTTON_WIDTH: usize = 106;

const TEXT_BUTTON_HEIGHT: usize = 40;

const SVG_BUTTON_REL_X: usize = 22;

const SVG_BUTTON_REL_Y: usize = 50;

const SVG_BUTTON_WIDTH: usize = 44;

const SVG_BUTTON_HEIGHT: usize = 40;

const ICON_TEXT_BUTTON_REL_X: usize = 20;

const ICON_TEXT_BUTTON_REL_Y: usize = 50;

const ICON_TEXT_BUTTON_WIDTH: usize = 138;

const ICON_TEXT_BUTTON_HEIGHT: usize = 40;

const GENERIC_ACTION_WIDTH: usize = 344;

const GENERIC_ACTION_HEIGHT: usize = 132;

const BINARY_CHOICE_ACTION_HEIGHT: usize = 156;

const TABS_ACTION_WIDTH: usize = 520;

const ACTION_MARKER_HEIGHT: usize = 4;

const HERO_Y: usize = 136;

const HERO_WIDTH: usize = 710;

const HERO_HEIGHT: usize = 244;

const HERO_PREVIEW_X: usize = PREVIEW_X + 34;

const HERO_PREVIEW_Y: usize = HERO_Y + 86;

const PANEL_ACTION_WIDTH: usize = 676;

const PANEL_ACTION_HEIGHT: usize = 344;

fn is_button_page(page: &str) -> bool {
    matches!(
        page,
        "button" | "text-button" | "svg-button" | "icon-text-button"
    )
}

#[cfg(test)]
pub(super) const HERO_PREVIEW_X_FOR_TEST: usize = HERO_PREVIEW_X;

#[cfg(test)]
pub(super) const HERO_PREVIEW_Y_FOR_TEST: usize = HERO_PREVIEW_Y;

#[path = "preview_detail_interaction/rect_preview_scroll.rs"]
mod rect_preview_scroll;
pub(super) use rect_preview_scroll::{
    button_action_hit_rect, component_action_hit_rect, draw_runtime_state, preview_scroll_x,
    preview_scroll_y, selected_hero_rect, selected_hero_y,
};
