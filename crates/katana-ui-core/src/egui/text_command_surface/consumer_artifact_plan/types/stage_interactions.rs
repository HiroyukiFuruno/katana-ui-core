use super::execution_frame::{interaction_error, show_frame};

use super::support::raw_input;

use super::text_interactions::{
    apply_scroll, apply_text_input, complete_search_navigation, complete_search_trace,
    complete_selection,
};

use super::{
    ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey, EguiTextCommandSurfaceHostRoot,
    GenericInteractionClass,
};

use crate::egui::text_command_surface::{KucInteractionActionClass, KucInteractionSelector};

#[path = "stage_interactions_clipboard.rs"]
mod clipboard;

#[path = "stage_interactions/scope.rs"]
mod scope;

#[cfg(test)]
#[path = "stage_interactions_search_tests.rs"]
mod search_tests;

pub(super) use clipboard::apply_clipboard_stage;

const RESIZED_VIEWPORT_DIMENSIONS: (u32, u32) = (900, 520);

fn apply_bound_action(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    action_target: &str,
    action_class: KucInteractionActionClass,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request(KucInteractionSelector::new(action_target, action_class))
        .map_err(interaction_error)?;
    let mut input = raw_input(GenericInteractionClass::ToolbarActivation);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_bound_action_event(applied.contains_command_activation(
        action_target,
        action_class == KucInteractionActionClass::FloatingToolbar,
    ))
    .map(|()| applied)
}

fn ensure_viewport_resize(
    before: (u32, u32),
    after: (u32, u32),
) -> Result<(), ConsumerArtifactPlanError> {
    if before == after {
        return Err(interaction_error(
            "viewport resize did not change root dimensions",
        ));
    }
    if after != RESIZED_VIEWPORT_DIMENSIONS {
        return Err(interaction_error(
            "viewport resize did not produce the requested root dimensions",
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "stage_interactions/tests.rs"]
mod tests;

#[path = "stage_interactions/apply_context_menu.rs"]
mod apply_context_menu;
use apply_context_menu::ensure_bound_action_event;
#[cfg(test)]
use apply_context_menu::ensure_context_menu_opened;
pub(super) use apply_context_menu::render_stage;
