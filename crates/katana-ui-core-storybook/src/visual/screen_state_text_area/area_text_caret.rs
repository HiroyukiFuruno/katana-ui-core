use super::{
    StorybookScreenState, StorybookUiOptionContract, TEXT_AREA_CARET_BLINK_FRAMES, TextAreaAction,
};

impl StorybookScreenState {
    #[cfg(test)]
    pub(in crate::visual) fn update_text_area_caret_visibility(
        &mut self,
        elapsed_frames: usize,
    ) -> bool {
        self.update_text_area_caret_visibility_for(
            super::super::text_area_screen_state::DEFAULT_TEXT_AREA_INSTANCE,
            elapsed_frames,
        )
    }

    pub(in crate::visual) fn update_text_area_caret_visibility_for(
        &mut self,
        instance: &'static str,
        elapsed_frames: usize,
    ) -> bool {
        if !self.text_area_focused_for(instance) {
            return self.set_text_area_caret_visibility_for(instance, false);
        }
        let blink_index = elapsed_frames / TEXT_AREA_CARET_BLINK_FRAMES;
        self.set_text_area_caret_visibility_for(instance, blink_index.is_multiple_of(2))
    }

    pub(in crate::visual) fn register_text_area_resize_drag_for(
        &mut self,
        instance: &'static str,
        width_delta: usize,
        height_delta: usize,
    ) -> bool {
        let runtime = self.text_area_runtime_for(instance);
        if runtime.resize_width_delta() == width_delta
            && runtime.resize_height_delta() == height_delta
        {
            return false;
        }
        self.action_count += 1;
        let outcome = self.apply_core_text_area_resize_action_for(
            instance,
            TextAreaAction::resize(width_delta as u16, height_delta as u16),
        );
        self.sync_text_area_runtime_for(instance, outcome);
        self.last_action = "text_area_resize_drag";
        self.last_event = "text_area_resized";
        self.last_setting = "text_area.resize_enabled";
        self.last_setting_value = "drag";
        self.state_label = "size=changed";
        true
    }

    pub(super) fn apply_text_area_value_for(
        &mut self,
        instance: &'static str,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) {
        self.action_count += 1;
        let scroll_offset = if self
            .text_area_runtime_for(instance)
            .vertical_scroll_enabled()
        {
            self.text_area_max_scroll_offset_for(instance)
        } else {
            0
        };
        {
            let runtime = self.text_area_runtime_mut_for(instance);
            runtime.uses_live_value = true;
            runtime.caret_visible = true;
            runtime.scroll_offset = scroll_offset;
        }
        self.last_action = action;
        self.last_event = event;
        self.last_setting = "text_area.value";
        self.last_setting_value = "keyboard";
        self.state_label = state;
    }

    pub(super) fn set_text_area_caret_visibility_for(
        &mut self,
        instance: &'static str,
        visible: bool,
    ) -> bool {
        let runtime = self.text_area_runtime_mut_for(instance);
        if runtime.caret_visible == visible {
            return false;
        }
        runtime.caret_visible = visible;
        true
    }

    pub(in crate::visual) fn apply_text_area_contract_option_for(
        &mut self,
        instance: &'static str,
        option: StorybookUiOptionContract,
    ) {
        let runtime = self.text_area_runtime_mut_for(instance);
        match option.setting {
            "text_area.wrap_policy" => runtime.wrap_enabled = option.after != "None",
            "text_area.resize_enabled" => runtime.resize_enabled = option.after == "true",
            "text_area.disabled" => runtime.disabled = option.after == "true",
            "text_area.readonly" => runtime.readonly = option.after == "true",
            "text_area.value" => {
                runtime.value = option.after.to_string();
                runtime.uses_live_value = true;
            }
            "text_area.vertical_scroll_enabled" => {
                runtime.vertical_scroll_enabled = option.after == "true";
            }
            "text_area.horizontal_scroll_enabled" => {
                runtime.horizontal_scroll_enabled = option.after == "true";
                runtime.wrap_enabled = false;
            }
            "text_area.vertical_scrollbar_visible" => {
                runtime.vertical_scrollbar_visible =
                    option.after == "true" && runtime.vertical_scroll_enabled;
            }
            "text_area.horizontal_scrollbar_visible" => {
                runtime.horizontal_scrollbar_visible =
                    option.after == "true" && runtime.horizontal_scroll_enabled;
                runtime.wrap_enabled = false;
            }
            _ => {}
        }
    }
}
