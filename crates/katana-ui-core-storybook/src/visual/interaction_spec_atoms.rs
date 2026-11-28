use super::StorybookInteractionSpec;

#[path = "interaction_spec_atoms_controls.rs"]
mod interaction_spec_atoms_controls;
#[path = "interaction_spec_atoms_foundation.rs"]
mod interaction_spec_atoms_foundation;

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    interaction_spec_atoms_foundation::for_page(page)
        .or_else(|| interaction_spec_atoms_controls::for_page(page))
}
