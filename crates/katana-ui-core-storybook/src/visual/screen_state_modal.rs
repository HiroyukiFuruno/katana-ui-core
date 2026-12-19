use super::screen_state::StorybookScreenState;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiActionResult};

use katana_ui_core::molecule::{Modal, ModalOverlay, ModalParentInteraction};

use katana_ui_core::render_model::UiTree;

const FOCUS_RETURN_TARGET: &str = "trigger:open-modal";

const OVERLAY_FOCUS_RETURN_TARGET: &str = "trigger:open-overlay";

#[cfg(test)]
#[path = "screen_state_modal/tests.rs"]
mod tests;

#[path = "screen_state_modal/modal_overlay_register.rs"]
mod modal_overlay_register;

#[path = "screen_state_modal/modal_register_overlay.rs"]
mod modal_register_overlay;
use modal_register_overlay::{modal_overlay_backdrop_result, modal_overlay_focus_result};

#[cfg(test)]
use modal_register_overlay::modal_fixture;
