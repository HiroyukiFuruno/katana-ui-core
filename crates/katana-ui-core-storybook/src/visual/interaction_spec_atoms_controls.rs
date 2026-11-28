use super::super::StorybookInteractionSpec;

#[path = "interaction_spec_atoms_buttons.rs"]
mod interaction_spec_atoms_buttons;
#[path = "interaction_spec_atoms_primitives.rs"]
mod interaction_spec_atoms_primitives;

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    interaction_spec_atoms_buttons::for_page(page)
        .or_else(|| interaction_spec_atoms_primitives::for_page(page))
}
