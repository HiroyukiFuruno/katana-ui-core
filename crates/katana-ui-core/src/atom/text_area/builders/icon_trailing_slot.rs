use super::{
    TextArea, UiClearActionSpec, UiIconProps, UiSlotPlacement, UiSlotSpec, UiSvgPaintPolicy,
};

impl TextArea {
    #[must_use]
    pub fn leading_svg_icon_slot(
        self,
        label: impl Into<String>,
        svg_source: impl Into<String>,
    ) -> Self {
        self.leading_icon_slot(label, text_area_entry_icon(svg_source, "leading"))
    }

    #[must_use]
    pub fn trailing_slot(mut self, label: impl Into<String>) -> Self {
        self.options.trailing_slot = Some(UiSlotSpec::new(UiSlotPlacement::Trailing, label));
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
        if self.options.trailing_slot.is_none() {
            self.options.trailing_slot = Some(button.clone());
        }
        self.options.trailing_icon_buttons.push(button);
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
            text_area_entry_icon(svg_source, "trailing-action"),
            callback,
        )
    }

    #[must_use]
    pub fn clear_action(mut self, label: impl Into<String>) -> Self {
        self.options.clear_action = Some(UiClearActionSpec::new(label));
        self
    }
}

pub(super) fn text_area_entry_icon(
    svg_source: impl Into<String>,
    role: impl Into<String>,
) -> UiIconProps {
    UiIconProps::new(svg_source)
        .role(role)
        .color_token("text")
        .theme_token("text")
        .paint_policy(UiSvgPaintPolicy::CurrentColor)
}
