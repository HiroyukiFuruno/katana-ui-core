use super::screen_state::StorybookScreenState;

use super::storybook_ui_option_contract::StorybookUiOptionContract;

use katana_ui_core::widget::atoms::TextAreaAction;

const TEXT_AREA_CARET_BLINK_FRAMES: usize = 30;

pub(super) enum TextAreaInputKey {
    Character(char),
    Backspace,
    Newline,
    Submit,
}

#[cfg(test)]
#[path = "screen_state_text_area/tests.rs"]
mod tests;

#[path = "screen_state_text_area/area_text_caret.rs"]
mod area_text_caret;

#[path = "screen_state_text_area/area_text_register.rs"]
mod area_text_register;
