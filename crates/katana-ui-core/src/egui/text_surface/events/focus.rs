use crate::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceEvent, TextSurfaceFrameRecord,
};

pub(super) fn focus_events(
    ui: &egui::Ui,
    surface: &mut TextSurface,
    response: &egui::Response,
    frame: &TextSurfaceFrameRecord,
    pending_focus_request: Option<bool>,
    retain_pointer_focus: bool,
    pointer_excluded: bool,
) -> Vec<TextSurfaceEvent> {
    if pointer_excluded {
        return preserve_excluded_focus(surface, response);
    }
    if pointer_hits_gutter(response, frame) {
        return Vec::new();
    }
    if let Some(focused) = pending_focus_request {
        return apply_requested_focus(surface, response, focused);
    }
    if should_claim_focus(ui, surface, response, retain_pointer_focus) {
        response.request_focus();
        return set_focus(surface, true);
    }
    reconcile_focus(ui, surface, response, retain_pointer_focus)
}

fn preserve_excluded_focus(
    surface: &TextSurface,
    response: &egui::Response,
) -> Vec<TextSurfaceEvent> {
    if surface.state().text_area.focused {
        response.request_focus();
    }
    Vec::new()
}

fn pointer_hits_gutter(response: &egui::Response, frame: &TextSurfaceFrameRecord) -> bool {
    response
        .interact_pointer_pos()
        .map(super::surface_point)
        .is_some_and(|point| {
            frame
                .gutter
                .iter()
                .any(|gutter| super::contains(gutter.bounds, point))
        })
}

fn apply_requested_focus(
    surface: &mut TextSurface,
    response: &egui::Response,
    focused: bool,
) -> Vec<TextSurfaceEvent> {
    if focused {
        response.request_focus();
    } else {
        response.surrender_focus();
    }
    set_focus(surface, focused)
}

fn should_claim_focus(
    ui: &egui::Ui,
    surface: &TextSurface,
    response: &egui::Response,
    retain_pointer_focus: bool,
) -> bool {
    response.is_pointer_button_down_on()
        || response.clicked()
        || response.drag_started()
        || physical_primary_input(ui, response, retain_pointer_focus)
        || (response.has_focus() && !surface.state().text_area.focused)
}

fn physical_primary_input(
    ui: &egui::Ui,
    response: &egui::Response,
    retain_pointer_focus: bool,
) -> bool {
    retain_pointer_focus
        && ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(event, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, .. } if response.rect.contains(*pos))
            })
        })
}

fn reconcile_focus(
    ui: &egui::Ui,
    surface: &mut TextSurface,
    response: &egui::Response,
    retain_pointer_focus: bool,
) -> Vec<TextSurfaceEvent> {
    if retain_pointer_focus && surface.state().text_area.focused && !response.has_focus() {
        response.request_focus();
        return Vec::new();
    }
    if response.lost_focus() && surface.state().text_area.focused {
        return set_focus(surface, false);
    }
    if surface.state().text_area.focused
        && !response.has_focus()
        && ui.ctx().memory(|memory| {
            memory
                .focused()
                .is_none_or(|focused| focused == response.id)
        })
    {
        response.request_focus();
    }
    Vec::new()
}

pub(super) fn set_focus(surface: &mut TextSurface, focused: bool) -> Vec<TextSurfaceEvent> {
    surface
        .apply_action(TextSurfaceAction::SetFocus(focused))
        .events
}
