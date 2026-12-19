use super::{
    ColorPicker, ColorPickerScreenState, ColorPickerUpdate, ComponentAction, DRAG_HUE, DRAG_VALUE,
    EYEDROPPER_CALLBACK, RgbaColor, UiAction,
};

impl ColorPickerScreenState {
    #[cfg(test)]
    pub(in crate::visual) fn rgba_label(&self) -> String {
        self.value.css_rgba()
    }

    pub(in crate::visual) const fn has_committed_color(&self) -> bool {
        self.color_changed
    }

    pub(in crate::visual) const fn blocks_writes(&self) -> bool {
        self.readonly
    }

    pub(in crate::visual) const fn blocks_focus(&self) -> bool {
        self.disabled
    }

    pub(super) fn apply_focus(&mut self) -> ColorPickerUpdate {
        let mut picker = self.core_picker(false, false);
        let result = picker.apply_action(&UiAction::focus(picker.state_id().clone()));
        assert!(result.handled, "core color picker must handle focus");
        self.callback_action = "color_picker_focus";
        ColorPickerUpdate::counted(
            "color_picker_focus",
            "color_picker_focused",
            "focus=true",
            "color_picker.focus",
        )
    }

    pub(super) fn apply_hover(&mut self) -> ColorPickerUpdate {
        let mut picker = self.core_picker(false, false);
        let result = picker.apply_action(&UiAction::hover(picker.state_id().clone(), true));
        assert!(result.handled, "core color picker must handle hover");
        self.callback_action = "color_picker_hover";
        ColorPickerUpdate::counted(
            "color_picker_hover",
            "color_picker_hovered",
            "hover=true",
            "color_picker.hover",
        )
    }

    pub(super) fn apply_blocked_write(
        &mut self,
        readonly: bool,
        disabled: bool,
    ) -> ColorPickerUpdate {
        let mut picker = self.core_picker(readonly, disabled);
        let result = picker.apply_action(&UiAction::color_drag(
            picker.state_id().clone(),
            DRAG_VALUE,
            DRAG_HUE,
            true,
        ));
        assert!(!result.handled, "core color picker must block this write");
        if disabled {
            self.callback_action = "color_picker_disabled_blocked";
            return ColorPickerUpdate::uncounted(
                "color_picker_disabled_blocked",
                "color_picker_focus_blocked",
                "color_picker.disabled.blocks_focus",
                "color_picker.disabled",
            );
        }
        self.callback_action = "color_picker_readonly_blocked";
        ColorPickerUpdate::uncounted(
            "color_picker_readonly_blocked",
            "color_picker_write_blocked",
            "color_picker.readonly.blocks_writes",
            "color_picker.readonly",
        )
    }

    pub(super) fn core_picker(&self, readonly: bool, disabled: bool) -> ColorPicker {
        ColorPicker::new("Storybook color picker")
            .rgba(RgbaColor::new(
                self.value.red,
                self.value.green,
                self.value.blue,
                self.value.alpha,
            ))
            .hue(self.hue)
            .eyedropper_callback(EYEDROPPER_CALLBACK)
            .readonly(readonly || self.readonly)
            .disabled(disabled || self.disabled)
    }
}
