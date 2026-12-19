use super::modal_render::overlay_dialog_props;

use crate::component::ComponentAction;

use crate::interaction::{UiAction, UiActionResult, UiActionSource};

use crate::molecule::state::MoleculeState;

use crate::render_model::{UiModalPlacement, UiNode, UiNodeKind, UiStateId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModalOverlay {
    label: String,
    state: MoleculeState,
    backdrop: String,
    focus_trap: bool,
    focus_return: String,
    dismiss_policy: String,
    escape_dismiss: bool,
    outside_click_dismiss: bool,
    placement: UiModalPlacement,
    children: Vec<UiNode>,
}

impl From<ModalOverlay> for UiNode {
    fn from(value: ModalOverlay) -> Self {
        let modal_props = overlay_dialog_props(
            &value.backdrop,
            value.focus_trap,
            &value.focus_return,
            &value.dismiss_policy,
            value.escape_dismiss,
            value.outside_click_dismiss,
            value.placement,
        );
        let mut node = value
            .state
            .node(UiNodeKind::ModalOverlay, value.label)
            .modal(modal_props);
        for child in value.children {
            node = node.child(child);
        }
        node
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModalOverlayLifecycleAction {
    Escape,
    Backdrop,
}

impl ModalOverlayLifecycleAction {
    fn from_ui_action(action: &UiAction) -> Option<Self> {
        match action {
            UiAction::Press {
                source: UiActionSource::ModalEscape,
                ..
            } => Some(Self::Escape),
            UiAction::Press {
                source: UiActionSource::ModalBackdrop,
                ..
            } => Some(Self::Backdrop),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_dispatch_rejects_unrelated_action() {
        let overlay = ModalOverlay::new("Modal");
        assert_eq!(
            None,
            ModalOverlayLifecycleAction::from_ui_action(&UiAction::focus(
                overlay.state_id().clone()
            ))
        );
    }
}

#[path = "modal_overlay/overlay_presentation.rs"]
mod overlay_presentation;
