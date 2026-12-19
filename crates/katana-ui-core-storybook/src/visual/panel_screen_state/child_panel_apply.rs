use super::{
    ACTION_SCROLL, DETAILS_SCROLL_Y, MAX_SCROLL_X, MAX_SCROLL_Y, NAV_SCROLL_Y, PREVIEW_SCROLL_X,
    PREVIEW_SCROLL_Y, PanelChildKey, PanelChildState, PanelOptionControl, PanelScreenState,
    PanelScreenUpdate, panel_scroll_state,
};

impl PanelChildKey {
    pub(in super::super) const fn label(self) -> &'static str {
        match self {
            Self::Navigation => "nav",
            Self::Preview => "preview",
            Self::Details => "details",
        }
    }
}

impl PanelChildState {
    pub(super) const fn new(scroll_x: u32, scroll_y: u32) -> Self {
        Self {
            scroll_x,
            scroll_y,
            scrollbar_visible: true,
        }
    }
}

impl Default for PanelScreenState {
    fn default() -> Self {
        Self {
            active_panel: PanelChildKey::Preview,
            navigation: PanelChildState::new(0, NAV_SCROLL_Y),
            preview: PanelChildState::new(PREVIEW_SCROLL_X, PREVIEW_SCROLL_Y),
            details: PanelChildState::new(0, DETAILS_SCROLL_Y),
            focused: false,
            hovered: false,
            resized: false,
        }
    }
}

impl PanelScreenState {
    pub(in super::super) fn child(self, panel: PanelChildKey) -> PanelChildState {
        match panel {
            PanelChildKey::Navigation => self.navigation,
            PanelChildKey::Preview => self.preview,
            PanelChildKey::Details => self.details,
        }
    }

    pub(in super::super) fn apply_preview_action(&mut self) -> PanelScreenUpdate {
        let panel = self.active_panel;
        let state = self.child_mut(panel);
        state.scroll_x = ACTION_SCROLL.min(MAX_SCROLL_X);
        state.scroll_y = ACTION_SCROLL.min(MAX_SCROLL_Y);
        PanelScreenUpdate::new(
            "panel_scroll_preview",
            "panel_scroll_changed",
            "panel.nested_state",
            "advanced",
            "panel_scroll=advanced",
        )
    }

    pub(in super::super) fn apply_option(
        &mut self,
        control: PanelOptionControl,
    ) -> PanelScreenUpdate {
        match control {
            PanelOptionControl::ActivePanel(panel) => self.select_panel(panel),
            PanelOptionControl::ScrollbarVisible(visible) => self.set_scrollbar_visible(visible),
        }
    }

    pub(in super::super) fn apply_keyboard_scroll(&mut self) -> PanelScreenUpdate {
        self.focused = true;
        self.active_panel = PanelChildKey::Preview;
        let preview = self.child_mut(PanelChildKey::Preview);
        preview.scroll_x = ACTION_SCROLL.min(MAX_SCROLL_X);
        preview.scroll_y = ACTION_SCROLL.min(MAX_SCROLL_Y);
        PanelScreenUpdate::new(
            "panel_keyboard_scroll",
            "panel_scroll_changed",
            "panel.keyboard",
            "scroll_preview",
            "keyboard_scroll=preview",
        )
    }

    pub(in super::super) fn apply_resize(&mut self) -> PanelScreenUpdate {
        self.resized = true;
        self.active_panel = PanelChildKey::Preview;
        let preview = self.child_mut(PanelChildKey::Preview);
        preview.scroll_x = MAX_SCROLL_X / 2;
        preview.scroll_y = MAX_SCROLL_Y / 2;
        PanelScreenUpdate::new(
            "panel_resize",
            "panel_resized",
            "panel.resize",
            "preview",
            "resize=preview",
        )
    }

    pub(in super::super) fn scroll_vertical(&mut self, panel: PanelChildKey, delta_y: f32) -> bool {
        self.active_panel = panel;
        let state = self.child_mut(panel);
        let before = state.scroll_y;
        state.scroll_y = next_scroll(state.scroll_y, MAX_SCROLL_Y, delta_y);
        before != state.scroll_y
    }

    pub(in super::super) fn scroll_horizontal(
        &mut self,
        panel: PanelChildKey,
        delta_x: f32,
    ) -> bool {
        self.active_panel = panel;
        let state = self.child_mut(panel);
        let before = state.scroll_x;
        state.scroll_x = next_scroll(state.scroll_x, MAX_SCROLL_X, delta_x);
        before != state.scroll_x
    }

    pub(super) fn select_panel(&mut self, panel: PanelChildKey) -> PanelScreenUpdate {
        self.active_panel = panel;
        PanelScreenUpdate::new(
            "panel_active_select",
            "panel_active_changed",
            "panel.active",
            panel.label(),
            "active_panel=changed",
        )
    }

    pub(super) fn set_scrollbar_visible(&mut self, visible: bool) -> PanelScreenUpdate {
        self.child_mut(self.active_panel).scrollbar_visible = visible;
        PanelScreenUpdate::new(
            if visible {
                "panel_scrollbar_show"
            } else {
                "panel_scrollbar_hide"
            },
            "panel_scrollbar_visibility_changed",
            "panel.scrollbar_visibility",
            if visible { "visible" } else { "hidden" },
            if visible {
                "panel_scrollbar=visible"
            } else {
                "panel_scrollbar=hidden"
            },
        )
    }

    pub(super) fn child_mut(&mut self, panel: PanelChildKey) -> &mut PanelChildState {
        match panel {
            PanelChildKey::Navigation => &mut self.navigation,
            PanelChildKey::Preview => &mut self.preview,
            PanelChildKey::Details => &mut self.details,
        }
    }
}

pub(super) fn next_scroll(current: u32, max_scroll: u32, delta: f32) -> u32 {
    panel_scroll_state::PanelScrollRegionModel::next_offset(
        current as usize,
        max_scroll as usize,
        delta,
    ) as u32
}
