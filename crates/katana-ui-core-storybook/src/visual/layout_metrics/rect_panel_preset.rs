use super::{
    BRAND_X, INSPECTOR_FIRST_ROW_Y_OFFSET, INSPECTOR_SECTION_X_OFFSET,
    INSPECTOR_SETTING_ROW_HEIGHT, INSPECTOR_SETTING_ROW_STEP, INSPECTOR_SETTING_ROW_WIDTH_OFFSET,
    INSPECTOR_WIDTH, INSPECTOR_X, INSPECTOR_Y, LayoutRect, NAV_FIRST_ROW_Y,
    NAV_PANEL_BOTTOM_MARGIN, NAV_PANEL_WIDTH_INSET, NAV_PANEL_X_INSET, NAV_PANEL_Y_INSET,
    NAV_ROW_HEIGHT, NAV_ROW_WIDTH, NAV_ROW_X, PANEL_SCROLLBAR_OFFSET_X, PANEL_SCROLLBAR_OFFSET_Y,
    PANEL_SCROLLBAR_STEP_X, PANEL_SCROLLBAR_WIDTH, THEME_CONTROL_GAP, THEME_CONTROL_HEIGHT,
    THEME_CONTROL_WIDTH, THEME_CONTROL_Y, VIEWPORT_HEIGHT, panel_active_rect,
};
#[cfg(test)]
use crate::visual::layout_metrics::CONTENT_HEIGHT;
#[cfg(test)]
use crate::visual::layout_metrics::INSPECTOR_HEIGHT;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_ACTIVE_HEIGHT;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_ACTIVE_Y;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_CONTAINER_PADDING;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_GAP;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_INACTIVE_HEIGHT;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_INACTIVE_Y;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_TAB_COUNT;
#[cfg(test)]
use crate::visual::layout_metrics::PRESET_WIDTH;
#[cfg(test)]
use crate::visual::layout_metrics::PREVIEW_X;
#[cfg(test)]
use crate::visual::render::HEIGHT;
#[cfg(test)]
use crate::visual::render::WIDTH;

impl LayoutRect {
    pub(in super::super) const fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub(in super::super) fn right(self) -> usize {
        self.x + self.width
    }

    pub(in super::super) fn bottom(self) -> usize {
        self.y + self.height
    }

    pub(in super::super) fn contains(self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    #[cfg(test)]
    pub(in super::super) fn overlaps(self, other: Self) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    #[cfg(test)]
    pub(in super::super) fn inside_canvas(self) -> bool {
        self.right() <= WIDTH && self.bottom() <= HEIGHT
    }

    #[cfg(test)]
    pub(in super::super) fn inside_content(self) -> bool {
        self.right() <= WIDTH && self.bottom() <= CONTENT_HEIGHT
    }
}

pub(in super::super) fn light_theme_rect() -> LayoutRect {
    LayoutRect::new(
        BRAND_X,
        THEME_CONTROL_Y,
        THEME_CONTROL_WIDTH,
        THEME_CONTROL_HEIGHT,
    )
}

pub(in super::super) fn dark_theme_rect() -> LayoutRect {
    LayoutRect::new(
        BRAND_X + THEME_CONTROL_WIDTH + THEME_CONTROL_GAP,
        THEME_CONTROL_Y,
        THEME_CONTROL_WIDTH,
        THEME_CONTROL_HEIGHT,
    )
}

pub(in super::super) fn navigation_menu_panel_rect() -> LayoutRect {
    LayoutRect::new(
        NAV_ROW_X - NAV_PANEL_X_INSET,
        NAV_FIRST_ROW_Y - NAV_PANEL_Y_INSET,
        NAV_ROW_WIDTH + NAV_PANEL_WIDTH_INSET,
        VIEWPORT_HEIGHT - NAV_FIRST_ROW_Y - NAV_PANEL_BOTTOM_MARGIN,
    )
}

#[cfg(test)]
pub(in super::super) fn preset_tab_rect(index: usize) -> LayoutRect {
    LayoutRect::new(
        PREVIEW_X + index * (PRESET_WIDTH + PRESET_GAP),
        PRESET_ACTIVE_Y,
        PRESET_WIDTH,
        PRESET_ACTIVE_HEIGHT,
    )
}

#[cfg(test)]
pub(in super::super) fn preset_tab_visual_rect(index: usize, active: bool) -> LayoutRect {
    let y = if active {
        PRESET_ACTIVE_Y
    } else {
        PRESET_INACTIVE_Y
    };
    let height = if active {
        PRESET_ACTIVE_HEIGHT
    } else {
        PRESET_INACTIVE_HEIGHT
    };
    LayoutRect::new(
        PREVIEW_X + index * (PRESET_WIDTH + PRESET_GAP),
        y,
        PRESET_WIDTH,
        height,
    )
}

#[cfg(test)]
pub(in super::super) fn preset_container_rect() -> LayoutRect {
    LayoutRect::new(
        PREVIEW_X - PRESET_CONTAINER_PADDING,
        PRESET_ACTIVE_Y - PRESET_CONTAINER_PADDING,
        PRESET_TAB_COUNT * PRESET_WIDTH
            + (PRESET_TAB_COUNT - 1) * PRESET_GAP
            + PRESET_CONTAINER_PADDING * 2,
        PRESET_ACTIVE_HEIGHT + PRESET_CONTAINER_PADDING * 2,
    )
}

pub(in super::super) fn navigation_hit_rect(row_y: usize) -> LayoutRect {
    LayoutRect::new(NAV_ROW_X, row_y, NAV_ROW_WIDTH, NAV_ROW_HEIGHT)
}

pub(in super::super) fn button_setting_hit_rect() -> LayoutRect {
    inspector_setting_row_hit_rect(0)
}

pub(in super::super) fn inspector_setting_row_hit_rect(index: usize) -> LayoutRect {
    LayoutRect::new(
        INSPECTOR_X + INSPECTOR_SECTION_X_OFFSET,
        INSPECTOR_Y + INSPECTOR_FIRST_ROW_Y_OFFSET + index * INSPECTOR_SETTING_ROW_STEP,
        INSPECTOR_WIDTH - INSPECTOR_SETTING_ROW_WIDTH_OFFSET,
        INSPECTOR_SETTING_ROW_HEIGHT,
    )
}

pub(in super::super) fn panel_active_nav_rect() -> LayoutRect {
    panel_active_rect(0)
}

pub(in super::super) fn panel_scrollbar_on_rect() -> LayoutRect {
    panel_scrollbar_rect(0)
}

pub(in super::super) fn panel_scrollbar_off_rect() -> LayoutRect {
    panel_scrollbar_rect(1)
}

pub(super) fn panel_scrollbar_rect(index: usize) -> LayoutRect {
    let base = button_setting_hit_rect();
    LayoutRect::new(
        base.x + PANEL_SCROLLBAR_OFFSET_X + index * PANEL_SCROLLBAR_STEP_X,
        base.y + PANEL_SCROLLBAR_OFFSET_Y,
        PANEL_SCROLLBAR_WIDTH,
        base.height,
    )
}

#[cfg(test)]
pub(in super::super) fn inspector_rect() -> LayoutRect {
    LayoutRect::new(INSPECTOR_X, INSPECTOR_Y, INSPECTOR_WIDTH, INSPECTOR_HEIGHT)
}
