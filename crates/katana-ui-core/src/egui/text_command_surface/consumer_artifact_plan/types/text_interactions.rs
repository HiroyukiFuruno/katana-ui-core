use super::execution_frame::{forward_stage_events, interaction_error, show_frame};

use super::support::raw_input;

use super::{
    ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey, EguiTextCommandSurfaceHostRoot,
    GenericInteractionClass,
};

pub(super) fn complete_search_navigation(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    key: ConsumerArtifactSearchNavigationKey,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut focus = frame
        .interaction_locator()
        .request_search_query_focus()
        .map_err(interaction_error)?;
    let mut focus_input = raw_input(GenericInteractionClass::Search);
    focus
        .apply_to_raw_input_once(&mut focus_input)
        .map_err(interaction_error)?;
    let focused = show_frame(root, context, focus_input)?;
    forward_stage_events(&focused)?;
    finish_search_navigation(root, context, focused, key)
}

fn finish_search_navigation(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    focused: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    key: ConsumerArtifactSearchNavigationKey,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    focused
        .interaction_locator()
        .begin_search_trace()
        .map_err(|_| interaction_error("search query focus was not established"))?;
    let mut input = raw_input(GenericInteractionClass::Search);
    input.events.push(match key {
        ConsumerArtifactSearchNavigationKey::Enter => key_event(egui::Key::Enter, false),
        ConsumerArtifactSearchNavigationKey::ArrowDown => key_event(egui::Key::ArrowDown, false),
        ConsumerArtifactSearchNavigationKey::ShiftEnter => key_event(egui::Key::Enter, true),
        ConsumerArtifactSearchNavigationKey::ArrowUp => key_event(egui::Key::ArrowUp, false),
    });
    show_frame(root, context, input)
}

fn key_event(key: egui::Key, shift: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers {
            shift,
            ..egui::Modifiers::NONE
        },
    }
}

#[cfg(test)]
#[path = "text_interactions/tests.rs"]
mod tests;

#[path = "text_interactions/text_complete_apply.rs"]
mod text_complete_apply;
pub(super) use text_complete_apply::{
    apply_scroll, apply_text_input, complete_search_trace, complete_selection,
};
#[cfg(test)]
pub(super) use text_complete_apply::{ensure_record_changed, ensure_scroll_changed};
