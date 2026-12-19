use super::screen_state::StorybookScreenState;

use super::screen_state_forms::{
    apply_binary_choice_focus, apply_binary_choice_option, apply_radio_selected_index_state,
    apply_radio_selected_state, radio_state_label,
};

use super::screen_state_setting_semantics::semantic_setting_state;

use super::screen_state_settings::{format_setting_action, format_setting_event};

use super::storybook_ui_option_contract::StorybookUiOptionContract;

use katana_ui_core::atom::Toggle;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

#[path = "screen_state_forms_checkbox_bridge.rs"]
mod checkbox_bridge;

#[cfg(test)]
#[path = "screen_state_forms_bridge/tests.rs"]
mod tests;

#[path = "screen_state_forms_bridge/register_field_form.rs"]
mod register_field_form;

#[path = "screen_state_forms_bridge/register_radio_toggle.rs"]
mod register_radio_toggle;
