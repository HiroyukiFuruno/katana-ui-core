use super::{
    ColorPickerAction, ColorPickerOptionState, ColorPickerScreenState, ColorPickerUpdate,
    ComponentAction, DEFAULT_HUE, DEFAULT_PANEL_SCALE_PERCENT, DEFAULT_VALUE, DRAG_HUE, DRAG_VALUE,
    EYEDROPPER_CALLBACK, FULL_PANEL_SCALE_PERCENT, RgbaActionValue, UiAction,
};

impl Default for ColorPickerOptionState {
    fn default() -> Self {
        Self {
            panel_open: false,
            blending_multiply: false,
            color_area_visible: false,
            trigger_large: false,
            title_customized: false,
            rgba_mode: true,
            panel_scale_percent: DEFAULT_PANEL_SCALE_PERCENT,
            trigger_border: true,
        }
    }
}

impl Default for ColorPickerScreenState {
    fn default() -> Self {
        Self {
            value: DEFAULT_VALUE,
            hue: DEFAULT_HUE,
            preview: true,
            readonly: false,
            disabled: false,
            color_changed: false,
            callback_action: "none",
            option_state: ColorPickerOptionState::default(),
        }
    }
}

impl ColorPickerScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: ColorPickerAction,
    ) -> ColorPickerUpdate {
        match action {
            ColorPickerAction::Drag => self.apply_drag(
                DRAG_VALUE,
                DRAG_HUE,
                "color_drag",
                "rgba_changed",
                "rgba=accent",
            ),
            ColorPickerAction::HueDrag => self.apply_drag(
                DRAG_VALUE,
                DRAG_HUE,
                "color_hue_drag",
                "hue_changed",
                "color_picker.hue=226",
            ),
            ColorPickerAction::AlphaDrag => self.apply_drag(
                DRAG_VALUE,
                DEFAULT_HUE,
                "color_alpha_drag",
                "alpha_changed",
                "color_picker.alpha=188",
            ),
            ColorPickerAction::Eyedropper => self.apply_eyedropper(),
            ColorPickerAction::Focus => self.apply_focus(),
            ColorPickerAction::Hover => self.apply_hover(),
            ColorPickerAction::ReadonlyBlocked => self.apply_blocked_write(true, false),
            ColorPickerAction::DisabledBlocked => self.apply_blocked_write(false, true),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "color_picker.rgba" => self.apply_option_color(DEFAULT_VALUE, DEFAULT_HUE),
            "color_picker.value" => self.apply_option_color(DRAG_VALUE, DEFAULT_HUE),
            "color_picker.open" => self.option_state.panel_open = true,
            "color_picker.hue" => self.hue = DEFAULT_HUE,
            "color_picker.alpha" => self.value.alpha = DEFAULT_VALUE.alpha,
            "color_picker.blending" => self.option_state.blending_multiply = true,
            "color_picker.color_area" => self.option_state.color_area_visible = true,
            "color_picker.trigger_size" => self.option_state.trigger_large = true,
            "color_picker.title" => self.option_state.title_customized = true,
            "color_picker.rgba_mode" => self.option_state.rgba_mode = false,
            "color_picker.panel_scale_percent" => {
                self.option_state.panel_scale_percent = FULL_PANEL_SCALE_PERCENT;
            }
            "color_picker.trigger_border" => self.option_state.trigger_border = false,
            "color_picker.eyedropper_callback" => {
                self.callback_action = "color_eyedropper_request";
            }
            "color_picker.readonly" => self.readonly = true,
            "color_picker.disabled" => self.disabled = true,
            _ => {}
        }
    }

    #[cfg(test)]
    pub(in crate::visual) const fn hue(&self) -> u16 {
        self.hue
    }

    #[cfg(test)]
    pub(in crate::visual) const fn alpha(&self) -> u8 {
        self.value.alpha
    }

    pub(in crate::visual) const fn callback_action(&self) -> &'static str {
        self.callback_action
    }

    #[cfg(test)]
    pub(in crate::visual) const fn option_state(&self) -> ColorPickerOptionState {
        self.option_state
    }

    pub(super) fn apply_drag(
        &mut self,
        value: RgbaActionValue,
        hue: u16,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> ColorPickerUpdate {
        let mut picker = self.core_picker(false, false);
        let result = picker.apply_action(&UiAction::color_drag(
            picker.state_id().clone(),
            value,
            hue,
            self.preview,
        ));
        assert!(result.handled, "core color picker must handle color drag");
        self.value = value;
        self.hue = picker.hue_value();
        self.preview = picker.previews_color();
        self.color_changed = true;
        self.callback_action = action;
        ColorPickerUpdate::counted(action, event, state, "color_picker.value")
    }

    pub(super) fn apply_eyedropper(&mut self) -> ColorPickerUpdate {
        let mut picker = self.core_picker(false, false);
        let result = picker.apply_action(&UiAction::invoke_callback(
            picker.state_id().clone(),
            EYEDROPPER_CALLBACK,
        ));
        assert!(
            result.handled,
            "core color picker must handle eyedropper callback"
        );
        self.callback_action = "color_eyedropper_request";
        ColorPickerUpdate::counted(
            "color_eyedropper_request",
            "eyedropper_requested",
            "color_picker.eyedropper=storybook-eyedropper",
            "color_picker.eyedropper_callback",
        )
    }

    pub(super) fn apply_option_color(&mut self, value: RgbaActionValue, hue: u16) {
        self.value = value;
        self.hue = hue;
        self.color_changed = true;
    }
}
