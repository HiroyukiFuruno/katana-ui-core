use super::{
    Badge, Input, UiClearActionSpec, UiIconProps, UiSlotPlacement, UiSlotSpec, UiSvgPaintPolicy,
};

impl Input {
    #[must_use]
    pub fn leading_slot(mut self, label: impl Into<String>) -> Self {
        self.state.text_entry.leading_slot = Some(UiSlotSpec::new(UiSlotPlacement::Leading, label));
        self
    }

    #[must_use]
    pub fn leading_slot_reserved(self, label: impl Into<String>) -> Self {
        self.leading_slot(label)
    }

    #[must_use]
    pub fn leading_icon_slot(mut self, label: impl Into<String>, icon: UiIconProps) -> Self {
        self.state.text_entry.leading_slot =
            Some(UiSlotSpec::icon(UiSlotPlacement::Leading, label, icon));
        self
    }

    #[must_use]
    pub fn leading_svg_icon_slot(
        self,
        label: impl Into<String>,
        svg_source: impl Into<String>,
    ) -> Self {
        self.leading_icon_slot(label, text_entry_icon(svg_source, "leading"))
    }

    #[must_use]
    pub fn trailing_slot(mut self, label: impl Into<String>) -> Self {
        self.state.text_entry.trailing_slot =
            Some(UiSlotSpec::new(UiSlotPlacement::Trailing, label));
        self
    }

    #[must_use]
    pub fn trailing_icon_button(
        mut self,
        label: impl Into<String>,
        icon: UiIconProps,
        callback: impl Into<String>,
    ) -> Self {
        let button = UiSlotSpec::icon_button(UiSlotPlacement::Trailing, label, icon, callback);
        if self.state.text_entry.trailing_slot.is_none() {
            self.state.text_entry.trailing_slot = Some(button.clone());
        }
        self.state.text_entry.trailing_icon_buttons.push(button);
        self
    }

    #[must_use]
    pub fn trailing_svg_icon_button(
        self,
        label: impl Into<String>,
        svg_source: impl Into<String>,
        callback: impl Into<String>,
    ) -> Self {
        self.trailing_icon_button(
            label,
            text_entry_icon(svg_source, "trailing-action"),
            callback,
        )
    }

    #[must_use]
    pub fn clear_action(mut self, label: impl Into<String>) -> Self {
        self.state.text_entry.clear_action = Some(UiClearActionSpec::new(label));
        self
    }

    #[must_use]
    pub fn input_background_token(mut self, value: impl Into<String>) -> Self {
        self.state.text_entry.background_token = value.into();
        self
    }

    #[must_use]
    pub fn submit_on_enter(mut self, value: bool) -> Self {
        self.state.text_entry.submit_on_enter = value;
        self
    }

    #[must_use]
    pub fn ime_enabled(mut self, value: bool) -> Self {
        self.state.text_entry.ime_enabled = value;
        self
    }

    #[must_use]
    pub fn emoji_enabled(mut self, value: bool) -> Self {
        self.state.text_entry.emoji_enabled = value;
        self
    }
}

pub(super) fn text_entry_icon(
    svg_source: impl Into<String>,
    role: impl Into<String>,
) -> UiIconProps {
    UiIconProps::new(svg_source)
        .role(role)
        .color_token("text")
        .theme_token("text")
        .paint_policy(UiSvgPaintPolicy::CurrentColor)
}

impl Badge {
    #[must_use]
    pub fn leading_icon(mut self, value: impl Into<String>) -> Self {
        self.state.status.leading_icon = value.into();
        self
    }
}
