use super::execution_frame::{forward_stage_events, interaction_error, show_frame};
use super::support::raw_input;
use super::{
    ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey, EguiTextCommandSurfaceHostRoot,
    GenericInteractionClass,
};

pub(super) fn apply_text_input(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    class: GenericInteractionClass,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let focused = complete_text_focus(root, context, frame)?;
    let before = focused.record().record_hash().to_owned();
    let applied = show_frame(root, context, raw_input(class))?;
    ensure_record_changed(&before, applied.record().record_hash()).map(|()| applied)
}

pub(super) fn apply_scroll(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let focused = complete_text_focus(root, context, frame)?;
    let before_scroll_y = focused.text_scroll_y();
    let before = focused.record().record_hash().to_owned();
    let scrolled = show_frame(root, context, raw_input(GenericInteractionClass::Scroll))?;
    ensure_scroll_changed(before_scroll_y, scrolled.text_scroll_y())?;
    ensure_record_changed(&before, scrolled.record().record_hash())?;
    Ok(scrolled)
}

pub(super) fn ensure_record_changed(
    before: &str,
    after: &str,
) -> Result<(), ConsumerArtifactPlanError> {
    if before == after {
        return Err(interaction_error(
            "text interaction did not change the retained text target",
        ));
    }
    Ok(())
}

pub(super) fn ensure_scroll_changed(
    before_scroll_y: i32,
    after_scroll_y: i32,
) -> Result<(), ConsumerArtifactPlanError> {
    if before_scroll_y == after_scroll_y {
        return Err(interaction_error(
            "scroll interaction did not move the retained viewport",
        ));
    }
    Ok(())
}

pub(super) fn complete_search_trace(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut continuation = frame
        .interaction_locator()
        .begin_search_trace()
        .map_err(interaction_error)?;
    loop {
        let mut input = raw_input(GenericInteractionClass::Search);
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(interaction_error)?;
        let next = show_frame(root, context, input)?;
        match continuation
            .advance(next.interaction_locator())
            .map_err(interaction_error)?
        {
            Some(next_continuation) => {
                forward_stage_events(&next)?;
                continuation = next_continuation;
            }
            None => return Ok(next),
        }
    }
}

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

pub(super) fn complete_selection(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let continuation = frame
        .interaction_locator()
        .begin_text_selection()
        .map_err(interaction_error)?;
    advance_text_interaction(root, context, continuation)
}

fn complete_text_focus(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let continuation = frame
        .interaction_locator()
        .begin_text_focus()
        .map_err(interaction_error)?;
    advance_text_interaction(root, context, continuation)
}

fn advance_text_interaction(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    mut continuation: crate::egui::text_command_surface::KucOpaqueTextSelectionContinuation,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    loop {
        let mut input = raw_input(GenericInteractionClass::Selection);
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(interaction_error)?;
        let next = show_frame(root, context, input)?;
        match continuation
            .advance(next.interaction_locator())
            .map_err(interaction_error)?
        {
            Some(next_continuation) => continuation = next_continuation,
            None => return Ok(next),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_navigation_keys_preserve_direction_and_shift() {
        let cases = [
            (
                ConsumerArtifactSearchNavigationKey::Enter,
                egui::Key::Enter,
                false,
            ),
            (
                ConsumerArtifactSearchNavigationKey::ArrowDown,
                egui::Key::ArrowDown,
                false,
            ),
            (
                ConsumerArtifactSearchNavigationKey::ShiftEnter,
                egui::Key::Enter,
                true,
            ),
            (
                ConsumerArtifactSearchNavigationKey::ArrowUp,
                egui::Key::ArrowUp,
                false,
            ),
        ];
        for (route, key, shift) in cases {
            let event = match route {
                ConsumerArtifactSearchNavigationKey::Enter => key_event(egui::Key::Enter, false),
                ConsumerArtifactSearchNavigationKey::ArrowDown => {
                    key_event(egui::Key::ArrowDown, false)
                }
                ConsumerArtifactSearchNavigationKey::ShiftEnter => {
                    key_event(egui::Key::Enter, true)
                }
                ConsumerArtifactSearchNavigationKey::ArrowUp => {
                    key_event(egui::Key::ArrowUp, false)
                }
            };
            assert!(
                matches!(event, egui::Event::Key { key: actual, pressed: true, modifiers, .. } if actual == key && modifiers.shift == shift)
            );
        }
    }

    #[test]
    fn search_navigation_rejects_a_real_frame_without_a_query_target() {
        use crate::egui::text_command_surface::{
            EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
            FullTextCommandSurfaceScenarioId,
        };

        let scenario = FullTextCommandSurfaceScenarioFactory::new()
            .issue(FullTextCommandSurfaceScenarioId::Resting)
            .expect("scenario issues");
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(scenario.into_lease().expect("scenario lease"))
            .expect("root retains");
        let context = egui::Context::default();
        let frame_without_query = show_frame(
            &mut root,
            &context,
            raw_input(GenericInteractionClass::Search),
        )
        .expect("unfocused query frame");

        let error = finish_search_navigation(
            &mut root,
            &context,
            frame_without_query,
            ConsumerArtifactSearchNavigationKey::Enter,
        )
        .expect_err("navigation requires a query target");

        assert!(
            error
                .to_string()
                .contains("search query focus was not established")
        );
    }
}
