use super::panel_scroll_state;

const NAV_SCROLL_Y: u32 = 48;

const PREVIEW_SCROLL_X: u32 = 96;

const PREVIEW_SCROLL_Y: u32 = 72;

const DETAILS_SCROLL_Y: u32 = 36;

const ACTION_SCROLL: u32 = 260;

const MAX_SCROLL_X: u32 = 480;

const MAX_SCROLL_Y: u32 = 380;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelChildKey {
    Navigation,
    Preview,
    Details,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelOptionControl {
    ActivePanel(PanelChildKey),
    ScrollbarVisible(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PanelChildState {
    pub(super) scroll_x: u32,
    pub(super) scroll_y: u32,
    pub(super) scrollbar_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PanelScreenState {
    pub(super) active_panel: PanelChildKey,
    pub(super) navigation: PanelChildState,
    pub(super) preview: PanelChildState,
    pub(super) details: PanelChildState,
    pub(super) focused: bool,
    pub(super) hovered: bool,
    pub(super) resized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PanelScreenUpdate {
    pub(super) action: &'static str,
    pub(super) event: &'static str,
    pub(super) setting: &'static str,
    pub(super) value: &'static str,
    pub(super) state: &'static str,
}

#[cfg(test)]
#[path = "panel_screen_state/tests.rs"]
mod tests;

#[path = "panel_screen_state/apply.rs"]
mod apply;

#[path = "panel_screen_state/child_panel_apply.rs"]
mod child_panel_apply;
