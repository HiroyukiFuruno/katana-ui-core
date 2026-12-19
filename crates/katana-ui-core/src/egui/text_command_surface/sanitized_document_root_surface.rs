use super::super::super::types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceFloatingPresentation,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceSearchPresentation,
};
use super::super::sanitized_command_projection_adapter::command_chrome_toolbar_presentation;
use super::super::sanitized_context_projection_adapter::context_menu_presentation;
use super::super::sanitized_document_root_input::SanitizedDocumentRootInput;
use super::super::sanitized_search_projection_adapter::SanitizedSearchPresentation;
use crate::atom::TextArea;
use crate::molecule::command_chrome::{CommandChromeFamilyId, FloatingCommandToolbarVisibility};
use crate::render_model::UiStateId;
use crate::text_surface::{
    TextSurface, TextSurfaceAccessibilityLabels, TextSurfaceAutomaticGutterPresentation,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

pub(super) fn from_input(
    input: &SanitizedDocumentRootInput,
) -> (EguiTextCommandSurface, EguiTextCommandSurfacePresentation) {
    let identity = format!(
        "kuc.sanitized-document/{}",
        input.identity.stable_fingerprint()
    );
    let state_id = UiStateId::new(identity.clone());
    let presentation = presentation_from_input(input);
    let text_area = TextArea::new(input.snapshot.clone())
        .stable_state_id(state_id.clone())
        .value(input.snapshot.clone())
        .readonly(input.readonly)
        .ime_enabled(true);
    let mut props =
        TextSurfaceProps::new(text_area, Vec::new(), TextSurfaceViewport::new(0, 0, 1, 1))
            .adapter_measured_viewport();
    props.accessibility_label = input.snapshot.clone();
    let text = TextSurface::new(props);
    let mut surface = EguiTextCommandSurface::new(text);
    let _ = surface.synchronize_presentation(presentation.clone());
    apply_internal_command_families(&mut surface, &identity);
    (surface, presentation)
}

fn apply_internal_command_families(surface: &mut EguiTextCommandSurface, identity: &str) {
    let primary = surface.toolbar.take().map(|toolbar| {
        toolbar.command_family(CommandChromeFamilyId::new(format!(
            "{identity}/primary-command-family"
        )))
    });
    let floating = surface.deferred_floating_toolbar.take().map(|toolbar| {
        toolbar.command_family(CommandChromeFamilyId::new(format!(
            "{identity}/floating-command-family"
        )))
    });
    surface.toolbar = primary;
    surface.deferred_floating_toolbar = floating;
    surface.synchronize_command_families(
        surface
            .toolbar
            .as_ref()
            .map(|toolbar| toolbar.command_family_id().clone()),
        surface
            .deferred_floating_toolbar
            .as_ref()
            .map(|toolbar| toolbar.command_family_id().clone()),
    );
}

pub(super) fn presentation_from_input(
    input: &SanitizedDocumentRootInput,
) -> EguiTextCommandSurfacePresentation {
    let mut presentation = base_presentation_from_input(input);
    presentation.search = input.search_projection.as_ref().map(|projection| {
        let search = SanitizedSearchPresentation::from(projection);
        EguiTextCommandSurfaceSearchPresentation {
            state_id: UiStateId::new(format!(
                "kuc.sanitized-document/{}/search",
                input.identity.stable_fingerprint()
            )),
            query_focus_request: None,
            label: search.label,
            value: search.value,
            navigation_focus_scope: Default::default(),
        }
    });
    presentation
}

pub(super) fn base_presentation_from_input(
    input: &SanitizedDocumentRootInput,
) -> EguiTextCommandSurfacePresentation {
    let state_id = UiStateId::new(format!(
        "kuc.sanitized-document/{}",
        input.identity.stable_fingerprint()
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(state_id),
        text: text_presentation(input),
        toolbar: input
            .command_projection
            .as_ref()
            .map(command_chrome_toolbar_presentation),
        floating: input
            .floating_command_projection
            .as_ref()
            .map(|projection| EguiTextCommandSurfaceFloatingPresentation {
                toolbar: command_chrome_toolbar_presentation(projection),
                visibility: FloatingCommandToolbarVisibility::Visible,
            }),
        search: None,
        context_menu: input
            .context_projection
            .as_ref()
            .map(context_menu_presentation),
    }
}

fn text_presentation(input: &SanitizedDocumentRootInput) -> TextSurfacePresentation {
    TextSurfacePresentation {
        value: input.snapshot.clone(),
        selection_start: 0,
        selection_end: 0,
        spans: Vec::new(),
        annotations: Vec::new(),
        automatic_gutter: Some(TextSurfaceAutomaticGutterPresentation::new()),
        accessibility_label: input.snapshot.clone(),
        accessibility_actions: TextSurfaceAccessibilityLabels::new(),
        context_target_label: None,
        disabled_reason: None,
        readonly: input.readonly,
        disabled: false,
        ime_enabled: true,
        input_policy: crate::text_surface::TextSurfaceInputPolicyPresentation::default(),
        scroll_request: None,
        focus_request: None,
    }
}

#[cfg(test)]
#[path = "sanitized_document_root_surface/tests.rs"]
mod tests;
