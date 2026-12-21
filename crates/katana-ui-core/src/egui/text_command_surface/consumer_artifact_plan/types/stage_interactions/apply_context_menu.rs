use super::{
    ConsumerArtifactPlanError, ConsumerArtifactSearchNavigationKey, EguiTextCommandSurfaceHostRoot,
    GenericInteractionClass, KucInteractionActionClass, apply_bound_action, apply_scroll,
    apply_text_input, complete_search_navigation, complete_search_trace, complete_selection,
    ensure_viewport_resize, interaction_error, raw_input, show_frame,
};

pub(in super::super) fn render_stage(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    class: GenericInteractionClass,
    action_target: &str,
    search_navigation_key: Option<ConsumerArtifactSearchNavigationKey>,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    if class == GenericInteractionClass::Search {
        let _ = root.reopen_search_for_artifact();
    }
    let frame = show_frame(root, context, raw_input(initial_class(class)))?;
    match class {
        GenericInteractionClass::TextInput | GenericInteractionClass::ImeCommit => {
            apply_text_input(root, context, frame, class)
        }
        GenericInteractionClass::Selection => complete_selection(root, context, frame),
        GenericInteractionClass::Scroll => apply_scroll(root, context, frame),
        GenericInteractionClass::ToolbarActivation => apply_bound_action(
            root,
            context,
            frame,
            action_target,
            KucInteractionActionClass::Toolbar,
        ),
        GenericInteractionClass::FloatingToolbar => {
            let selected = complete_selection(root, context, frame)?;
            apply_bound_action(
                root,
                context,
                selected,
                action_target,
                KucInteractionActionClass::FloatingToolbar,
            )
        }
        GenericInteractionClass::ContextMenu => apply_context_menu(root, context, frame, class),
        GenericInteractionClass::Search => match search_navigation_key {
            Some(key) => complete_search_navigation(root, context, frame, key),
            None => complete_search_trace(root, context, frame),
        },
        GenericInteractionClass::DiagnosticsScopeActivation => {
            super::scope::activate(root, context, frame, action_target)
        }
        GenericInteractionClass::AccessibilityActivation => {
            apply_accesskit_activation(root, context, frame, action_target)
        }
        GenericInteractionClass::ViewportResize => apply_viewport_resize(root, context, frame),
        GenericInteractionClass::Clipboard => Err(interaction_error(
            "clipboard stages require a typed host clipboard port",
        )),
    }
}

pub(super) fn apply_context_menu(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    class: GenericInteractionClass,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request_context_open()
        .map_err(interaction_error)?;
    let mut input = raw_input(class);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_context_menu_opened(
        applied.contains_context_menu_opened(),
        applied.context_menu_is_visible(),
    )
    .map(|()| applied)
}

pub(super) fn apply_accesskit_activation(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    action_target: &str,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let mut request = frame
        .interaction_locator()
        .request_accesskit_activation(action_target, KucInteractionActionClass::Toolbar)
        .map_err(interaction_error)?;
    let mut input = raw_input(GenericInteractionClass::AccessibilityActivation);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, input)?;
    ensure_bound_action_event(applied.contains_command_activation(action_target, false))
        .map(|()| applied)
}

pub(super) fn apply_viewport_resize(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> Result<
    crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    ConsumerArtifactPlanError,
> {
    let before = frame.record().dimensions();
    show_frame(
        root,
        context,
        raw_input(GenericInteractionClass::ViewportResize),
    )
    .and_then(|resized| {
        let after = resized.record().dimensions();
        ensure_viewport_resize(
            (before.width(), before.height()),
            (after.width(), after.height()),
        )
        .map(|()| resized)
    })
}

pub(super) fn ensure_bound_action_event(observed: bool) -> Result<(), ConsumerArtifactPlanError> {
    if !observed {
        return Err(interaction_error(
            "bound action did not emit an activation event",
        ));
    }
    Ok(())
}

pub(super) fn ensure_context_menu_opened(
    observed_event: bool,
    visible: bool,
) -> Result<(), ConsumerArtifactPlanError> {
    if !observed_event {
        return Err(interaction_error(
            "context menu did not emit an opened event",
        ));
    }
    if !visible {
        return Err(interaction_error("context menu was not visible"));
    }
    Ok(())
}

fn initial_class(class: GenericInteractionClass) -> GenericInteractionClass {
    match class {
        GenericInteractionClass::TextInput
        | GenericInteractionClass::ImeCommit
        | GenericInteractionClass::Scroll
        | GenericInteractionClass::Search
        | GenericInteractionClass::ViewportResize
        | GenericInteractionClass::Clipboard => GenericInteractionClass::Selection,
        _ => class,
    }
}
