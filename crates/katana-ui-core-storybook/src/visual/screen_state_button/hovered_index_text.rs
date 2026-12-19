use super::StorybookScreenState;

impl StorybookScreenState {
    pub(in crate::visual) fn set_hovered_text_input_icon_button_index(
        &mut self,
        index: Option<usize>,
    ) -> bool {
        if self.hovered_text_input_icon_button_index == index {
            return false;
        }
        self.hovered_text_input_icon_button_index = index;
        true
    }

    pub(in crate::visual) fn set_hovered_text_input_clear_action(&mut self, hovered: bool) -> bool {
        if self.hovered_text_input_clear_action == hovered {
            return false;
        }
        self.hovered_text_input_clear_action = hovered;
        true
    }

    pub(in crate::visual) fn set_hovered_text_area_icon_button_index(
        &mut self,
        index: Option<usize>,
    ) -> bool {
        if self.hovered_text_area_icon_button_index == index {
            return false;
        }
        self.hovered_text_area_icon_button_index = index;
        true
    }

    pub(in crate::visual) fn set_hovered_text_area_clear_action(&mut self, hovered: bool) -> bool {
        if self.hovered_text_area_clear_action == hovered {
            return false;
        }
        self.hovered_text_area_clear_action = hovered;
        true
    }

    pub(in crate::visual) fn set_hovered_toolbar_action_index(
        &mut self,
        index: Option<usize>,
    ) -> bool {
        if self.hovered_toolbar_action_index == index {
            return false;
        }
        self.hovered_toolbar_action_index = index;
        true
    }

    pub(in crate::visual) fn set_hovered_summary_index(&mut self, index: Option<usize>) -> bool {
        if self.hovered_summary_index == index {
            return false;
        }
        self.hovered_summary_index = index;
        true
    }

    pub(in crate::visual) fn has_widget_action(&self) -> bool {
        self.action_count > 0
    }

    pub(in crate::visual) fn release_button_press(&mut self) -> bool {
        if !self.button_pressed {
            return false;
        }
        self.button_pressed = false;
        self.state_label = "pressed=false";
        true
    }

    pub(in crate::visual) fn has_settings_override(&self) -> bool {
        self.settings_revision % 2 == 1
    }
}
