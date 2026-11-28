use super::StorybookInteractionSpec;

#[path = "interaction_spec_molecules_controls.rs"]
mod interaction_spec_molecules_controls;
#[path = "interaction_spec_molecules_navigation.rs"]
mod interaction_spec_molecules_navigation;
#[path = "interaction_spec_molecules_surface.rs"]
mod interaction_spec_molecules_surface;

pub(super) fn for_page(page: &str) -> Option<StorybookInteractionSpec> {
    interaction_spec_molecules_surface::for_page(page)
        .or_else(|| interaction_spec_molecules_controls::for_page(page))
        .or_else(|| interaction_spec_molecules_navigation::for_page(page))
}
