use super::{PanelChildKey, PanelScreenState, PanelScreenUpdate};

impl PanelScreenState {
    pub(in super::super) fn apply_hover(&mut self) -> PanelScreenUpdate {
        self.hovered = true;
        self.active_panel = PanelChildKey::Navigation;
        PanelScreenUpdate::new(
            "panel_hover",
            "panel_hovered",
            "panel.hover",
            "navigation",
            "hover=navigation",
        )
    }

    pub(in super::super) fn apply_focus(&mut self) -> PanelScreenUpdate {
        self.focused = true;
        self.active_panel = PanelChildKey::Details;
        PanelScreenUpdate::new(
            "panel_focus",
            "panel_focused",
            "panel.focus",
            "details",
            "focus=details",
        )
    }
}

impl PanelScreenUpdate {
    pub(super) const fn new(
        action: &'static str,
        event: &'static str,
        setting: &'static str,
        value: &'static str,
        state: &'static str,
    ) -> Self {
        Self {
            action,
            event,
            setting,
            value,
            state,
        }
    }
}
