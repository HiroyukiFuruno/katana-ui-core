use crate::event::EventRoute;

use crate::interaction::placement::{
    PlacementConsumer, PlacementEngine, PlacementRequest, PlacementResult,
};

use crate::render_model::{
    UiCommonProps, UiFormFieldProps, UiHostActionSpec, UiInteractionState, UiNode, UiNodeId,
    UiNodeKind, UiStateId,
};

use serde::{Deserialize, Serialize};

macro_rules! molecule_model {
    ($(#[$meta:meta])* $name:ident, $kind:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct $name {
            label: String,
            node_id: Option<UiNodeId>,
            state_id: UiStateId,
            common: UiCommonProps,
            selected_index: Option<usize>,
            invalid: bool,
            required: bool,
            control_state_id: Option<UiStateId>,
            helper_text: String,
            children: Vec<UiNode>,
        }

        impl $name {
            #[must_use]
            pub fn new(label: impl Into<String>) -> Self {
                Self {
                    label: label.into(),
                    node_id: None,
                    state_id: UiStateId::next_for($kind),
                    common: UiCommonProps::default(),
                    selected_index: None,
                    invalid: false,
                    required: false,
                    control_state_id: None,
                    helper_text: String::new(),
                    children: Vec::new(),
                }
            }

            #[must_use]
            pub fn common(mut self, value: UiCommonProps) -> Self {
                self.common = value;
                self
            }

            #[must_use]
            pub fn host_action(mut self, value: UiHostActionSpec) -> Self {
                self.common = self.common.host_action(value);
                self
            }

            #[must_use]
            pub fn child(mut self, child: impl Into<UiNode>) -> Self {
                self.children.push(child.into());
                self
            }

            #[must_use]
            pub fn children(&self) -> &[UiNode] {
                &self.children
            }

            #[must_use]
            pub fn selected_index(mut self, value: usize) -> Self {
                self.selected_index = Some(value);
                self
            }

            #[must_use]
            pub fn stable_node_id(mut self, value: impl Into<UiNodeId>) -> Self {
                self.node_id = Some(value.into());
                self
            }
        }

        impl From<$name> for UiNode {
            fn from(value: $name) -> Self {
                let mut node =
                    UiNode::from_state($kind, value.label, value.state_id)
                        .common(value.common)
                        .invalid(value.invalid)
                        .placeholder(value.helper_text.clone())
                        .form_field(UiFormFieldProps {
                            helper_text: value.helper_text,
                            required: value.required,
                            control_state_id: value.control_state_id,
                        })
                        .interaction(selected_interaction(value.selected_index));
                if let Some(node_id) = value.node_id {
                    node = node.stable_node_id(node_id);
                }
                for child in value.children {
                    node = node.child(child);
                }
                node
            }
        }
    };
}

molecule_model!(
    /// Basic inline menu container.
    ///
    /// Use `ContextMenu` for pointer / node anchored menus, submenu state,
    /// placement, focus return, and callback logs.
    Menu,
    UiNodeKind::Menu
);

molecule_model!(Toolbar, UiNodeKind::Toolbar);

molecule_model!(FormField, UiNodeKind::FormField);

#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MoleculeEventRouting;

#[cfg(test)]
#[path = "basic/tests.rs"]
mod tests;

#[path = "basic/selected_interaction.rs"]
mod selected_interaction;
use selected_interaction::selected_interaction;
