use super::screen_state::StorybookScreenState;

use super::storybook_ui_option_contract::StorybookUiOptionContract;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::widget::atoms::Input;

const TEXT_INPUT_CARET_BLINK_FRAMES: usize = 30;

#[cfg(test)]
#[path = "screen_state_text_input/tests.rs"]
mod tests;

#[path = "screen_state_text_input/input_text_caret.rs"]
mod input_text_caret;

#[path = "screen_state_text_input/input_text_register.rs"]
mod input_text_register;
