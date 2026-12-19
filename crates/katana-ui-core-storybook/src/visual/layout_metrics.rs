use super::render::{CANVAS_HEIGHT, VIEWPORT_HEIGHT};

pub(super) const CONTENT_HEIGHT: usize = CANVAS_HEIGHT;

pub(super) const MAX_SCROLL_Y: usize = CONTENT_HEIGHT - VIEWPORT_HEIGHT;

pub(super) const SCROLL_STEP: usize = 40;

pub(super) const NAV_WIDTH: usize = 280;

pub(super) const NAV_FIRST_ROW_Y: usize = 132;

pub(super) const NAV_ROW_X: usize = 14;

pub(super) const NAV_ROW_WIDTH: usize = 252;

pub(super) const NAV_ROW_HEIGHT: usize = 24;

pub(super) const NAV_ROW_STEP: usize = 28;

pub(super) const BRAND_X: usize = 22;

pub(super) const THEME_CONTROL_Y: usize = 64;

pub(super) const THEME_CONTROL_WIDTH: usize = 118;

pub(super) const THEME_CONTROL_HEIGHT: usize = 24;

pub(super) const THEME_CONTROL_GAP: usize = 0;

pub(super) const PREVIEW_X: usize = 310;

pub(super) const PRESET_ACTIVE_Y: usize = 104;

pub(super) const PRESET_INACTIVE_Y: usize = PRESET_ACTIVE_Y;

pub(super) const PRESET_WIDTH: usize = 106;

pub(super) const PRESET_ACTIVE_HEIGHT: usize = 32;

pub(super) const PRESET_INACTIVE_HEIGHT: usize = PRESET_ACTIVE_HEIGHT;

pub(super) const PRESET_GAP: usize = 0;

pub(super) const PRESET_TEXT_X_OFFSET: usize = 14;

#[cfg(test)]
pub(super) const PRESET_TAB_COUNT: usize = 7;

#[cfg(test)]
pub(super) const PRESET_INTERACTIVE_INDEX: usize = 1;

#[cfg(test)]
pub(super) const PRESET_CONTAINER_PADDING: usize = 5;

pub(super) const PRESET_ACTIVE_BOTTOM_BORDER_HEIGHT: usize = 3;

pub(super) const INSPECTOR_X: usize = 1072;

pub(super) const INSPECTOR_Y: usize = 22;

pub(super) const INSPECTOR_WIDTH: usize = 352;

pub(super) const INSPECTOR_HEIGHT: usize = VIEWPORT_HEIGHT - 44;

const INSPECTOR_SECTION_X_OFFSET: usize = 28;

const INSPECTOR_FIRST_ROW_Y_OFFSET: usize = 112;

const INSPECTOR_SETTING_ROW_WIDTH_OFFSET: usize = 56;

const INSPECTOR_SETTING_ROW_HEIGHT: usize = 22;

const INSPECTOR_SETTING_ROW_STEP: usize = 24;

const NAV_PANEL_X_INSET: usize = 6;

const NAV_PANEL_Y_INSET: usize = 8;

const NAV_PANEL_WIDTH_INSET: usize = 12;

const NAV_PANEL_BOTTOM_MARGIN: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LayoutRect {
    pub(super) x: usize,
    pub(super) y: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

pub(super) fn panel_active_preview_rect() -> LayoutRect {
    panel_active_rect(1)
}

pub(super) fn panel_active_details_rect() -> LayoutRect {
    panel_active_rect(2)
}

const PANEL_ACTIVE_OFFSET_X: usize = 94;

const PANEL_ACTIVE_STEP_X: usize = 62;

const PANEL_ACTIVE_WIDTH: usize = 58;

const PANEL_SCROLLBAR_OFFSET_X: usize = 164;

const PANEL_SCROLLBAR_STEP_X: usize = 54;

const PANEL_SCROLLBAR_OFFSET_Y: usize = 30;

const PANEL_SCROLLBAR_WIDTH: usize = 50;

fn panel_active_rect(index: usize) -> LayoutRect {
    let base = button_setting_hit_rect();
    LayoutRect::new(
        base.x + PANEL_ACTIVE_OFFSET_X + index * PANEL_ACTIVE_STEP_X,
        base.y,
        PANEL_ACTIVE_WIDTH,
        base.height,
    )
}

#[cfg(test)]
pub(super) fn storybook_content_right_edge() -> usize {
    inspector_rect().right()
}

#[cfg(test)]
mod tests;

#[path = "layout_metrics/rect_panel_preset.rs"]
mod rect_panel_preset;
pub(super) use rect_panel_preset::{
    button_setting_hit_rect, dark_theme_rect, inspector_setting_row_hit_rect, light_theme_rect,
    navigation_hit_rect, navigation_menu_panel_rect, panel_active_nav_rect,
    panel_scrollbar_off_rect, panel_scrollbar_on_rect,
};
#[cfg(test)]
pub(super) use rect_panel_preset::{
    inspector_rect, preset_container_rect, preset_tab_rect, preset_tab_visual_rect,
};
