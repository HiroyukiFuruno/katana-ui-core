use super::command_launcher_results::CommandPaletteRenderer;

use super::items::{ArrayEditorItem, CommandItem, TreeNode, TreeNodeKind};

use super::types::{StructuredTypedModel, TreeLineStyle};

use crate::component::ComponentAction;

use crate::interaction::{UiAction, UiActionResult, VirtualRange, VirtualizationConfig};

use crate::molecule::DisclosureTriggerArea;

use crate::molecule::state::MoleculeState;

use crate::molecule::virtualization::MoleculeVirtualization;

use crate::render_model::{
    UiCommonProps, UiInteractivePreset, UiNode, UiNodeKind, UiTreeLineStyle, UiTreeNodeKind,
    UiTreeNodeProps, UiTreeProps, UiTreeToggleTriggerArea,
};

use serde::{Deserialize, Serialize};

macro_rules! structured_molecule {
    ($name:ident, $item:ty, $kind:expr) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct $name {
            pub(super) label: String,
            pub(super) state: MoleculeState,
            pub(super) items: Vec<$item>,
            pub(super) model: StructuredTypedModel,
            pub(super) children: Vec<UiNode>,
        }

        impl $name {
            #[must_use]
            pub fn new(label: impl Into<String>) -> Self {
                Self {
                    label: label.into(),
                    state: MoleculeState::new($kind),
                    items: Vec::new(),
                    model: StructuredTypedModel::default(),
                    children: Vec::new(),
                }
            }

            #[must_use]
            pub fn item(mut self, item: $item) -> Self {
                self.items.push(item);
                self.state.item_count = self.items.len();
                self
            }

            #[must_use]
            pub fn child(mut self, child: impl Into<UiNode>) -> Self {
                self.children.push(child.into());
                self
            }

            #[must_use]
            pub fn open(mut self, value: bool) -> Self {
                self.state.open = value;
                self
            }

            #[must_use]
            pub fn selected_index(mut self, value: usize) -> Self {
                self.state.has_selection = true;
                self.state.selected_index = value;
                self
            }

            #[must_use]
            pub fn item_count(mut self, value: usize) -> Self {
                self.state.item_count = value;
                self
            }

            #[must_use]
            pub fn value(mut self, value: impl Into<String>) -> Self {
                self.state.value = value.into();
                self
            }
        }
    };
}

structured_molecule!(TreeView, TreeNode, UiNodeKind::TreeView);

structured_molecule!(CommandPalette, CommandItem, UiNodeKind::CommandPalette);

structured_molecule!(
    DynamicArrayEditor,
    ArrayEditorItem,
    UiNodeKind::DynamicArrayEditor
);

fn tree_row_interactive_common() -> UiCommonProps {
    UiInteractivePreset::control().apply_to_common_defaults(UiCommonProps::default())
}

fn trigger_area(value: DisclosureTriggerArea) -> UiTreeToggleTriggerArea {
    match value {
        DisclosureTriggerArea::IconOnly => UiTreeToggleTriggerArea::IconOnly,
        DisclosureTriggerArea::IconAndText => UiTreeToggleTriggerArea::IconAndText,
        DisclosureTriggerArea::WholeElement => UiTreeToggleTriggerArea::WholeElement,
        DisclosureTriggerArea::TextOnly => UiTreeToggleTriggerArea::TextOnly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_tree_ignores_targeted_press() {
        let mut tree = TreeView::new("Tree");
        tree.state.disabled = true;
        let action = UiAction::click(tree.state.state_id.clone());

        assert!(!tree.apply_action(&action).handled);
    }
}

#[path = "model/node_tree_ui.rs"]
mod node_tree_ui;
