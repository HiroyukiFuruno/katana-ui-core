#[path = "panel_scroll_state_overflow.rs"]
mod panel_scroll_state_overflow;

pub(crate) use self::panel_scroll_state_overflow::PanelScrollOverflowModel;

#[path = "panel_scroll_state_region.rs"]
mod panel_scroll_state_region;

pub(crate) use self::panel_scroll_state_region::PanelScrollRegionModel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelScrollRegion {
    Root,
    Navigation,
    Preview,
    Inspector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PanelOverflow {
    pub(super) viewport_width: usize,
    pub(super) viewport_height: usize,
    pub(super) content_width: usize,
    pub(super) content_height: usize,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct PanelScrollOffsets {
    pub(super) root_x: usize,
    pub(super) root_y: usize,
    pub(super) navigation_x: usize,
    pub(super) navigation_y: usize,
    pub(super) preview_x: usize,
    pub(super) preview_y: usize,
    pub(super) inspector_x: usize,
    pub(super) inspector_y: usize,
}

#[path = "panel_scroll_state/offset.rs"]
mod offset;

#[path = "panel_scroll_state/offset_x_max.rs"]
mod offset_x_max;
