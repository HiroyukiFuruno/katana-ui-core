mod focus;
mod ordered;
mod pointer;

use crate::egui::text_surface::model::EguiTextSurfaceInputPolicy;
use crate::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceEvent, TextSurfaceFrameRecord, TextSurfaceLayout,
    TextSurfacePoint,
};
use focus::{focus_events, set_focus};
use ordered::apply_keyboard;
pub(crate) use ordered::{OrderedKeyboardInput, OrderedKeyboardRouting};
use pointer::pointer_events;
#[cfg(test)]
use pointer::secondary_pointer_hit;

pub(crate) struct TextSurfaceInteraction;

impl TextSurfaceInteraction {
    pub(crate) fn apply_interactions(
        ui: &egui::Ui,
        response: &egui::Response,
        surface: &mut TextSurface,
        layout: &TextSurfaceLayout,
        frame: &TextSurfaceFrameRecord,
        input_policy: &EguiTextSurfaceInputPolicy,
        pending_focus_request: Option<bool>,
        pointer_exclusion_bounds: &[crate::render_model::UiRect],
    ) -> Vec<TextSurfaceEvent> {
        Self::apply_interactions_ordered(
            ui,
            response,
            surface,
            layout,
            frame,
            input_policy,
            pending_focus_request,
            pointer_exclusion_bounds,
            OrderedKeyboardRouting {
                handler: None,
                refresh: &mut |_| None,
            },
        )
    }

    pub(crate) fn apply_interactions_ordered(
        ui: &egui::Ui,
        response: &egui::Response,
        surface: &mut TextSurface,
        layout: &TextSurfaceLayout,
        frame: &TextSurfaceFrameRecord,
        input_policy: &EguiTextSurfaceInputPolicy,
        pending_focus_request: Option<bool>,
        pointer_exclusion_bounds: &[crate::render_model::UiRect],
        routing: OrderedKeyboardRouting<'_>,
    ) -> Vec<TextSurfaceEvent> {
        if ui.is_sizing_pass() {
            return Vec::new();
        }
        if let Some(events) = disabled_events(ui, response, surface) {
            return events;
        }
        let pointer_excluded = pointer_event_in_bounds(ui, pointer_exclusion_bounds);
        let accepts_text_input =
            response.has_focus() || ui.ctx().memory(|memory| memory.focused().is_none());
        let mut events = focus_events(
            ui,
            surface,
            response,
            frame,
            pending_focus_request,
            input_policy.retain_pointer_focus,
            pointer_excluded,
        );
        configure_focus_lock(ui, response, surface);
        if !pointer_excluded {
            events.extend(pointer_events(ui, response, surface, layout, frame));
        }
        if !surface.state().text_area.focused || !accepts_text_input {
            return events;
        }
        events.extend(keyboard_and_scroll(
            ui,
            response,
            surface,
            layout,
            input_policy,
            routing,
        ));
        events
    }
}

fn disabled_events(
    ui: &egui::Ui,
    response: &egui::Response,
    surface: &mut TextSurface,
) -> Option<Vec<TextSurfaceEvent>> {
    if !surface.state().text_area.disabled && ui.is_enabled() {
        return None;
    }
    consume_stale_ime_terminal(ui, surface);
    surface.suspend_pointer_interaction();
    response.surrender_focus();
    Some(if surface.state().text_area.focused {
        set_focus(surface, false)
    } else {
        Vec::new()
    })
}

fn consume_stale_ime_terminal(ui: &egui::Ui, surface: &mut TextSurface) {
    let has_terminal = ui.input(|input| {
        input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::Ime(egui::ImeEvent::Commit(_))))
    });
    if !has_terminal {
        return;
    }
    let _ = surface.consume_stale_ime_terminal();
}

fn configure_focus_lock(ui: &egui::Ui, response: &egui::Response, surface: &TextSurface) {
    if surface.state().text_area.focused {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    /* WHY: 挿入設定のTabはeguiのフォーカス移動より先に本文へ配送する。 */
                    tab: surface.props().text_area.options().tab_behavior
                        == crate::atom::TextAreaTabBehavior::InsertTab,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
    }
}

fn keyboard_and_scroll(
    ui: &egui::Ui,
    response: &egui::Response,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    input_policy: &EguiTextSurfaceInputPolicy,
    routing: OrderedKeyboardRouting<'_>,
) -> Vec<TextSurfaceEvent> {
    let mut events = apply_keyboard(
        ui,
        surface,
        layout,
        input_policy,
        routing.handler,
        routing.refresh,
    );
    let scroll = ui.input(|input| input.smooth_scroll_delta());
    if scroll != egui::Vec2::ZERO && (response.hovered() || response.has_focus()) {
        events.extend(
            surface
                .apply_action(TextSurfaceAction::ScrollBy {
                    delta_x: scroll.x.round() as i32,
                    delta_y: scroll.y.round() as i32,
                })
                .events,
        );
    }
    events
}

fn pointer_event_in_bounds(ui: &egui::Ui, bounds: &[crate::render_model::UiRect]) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| {
            let egui::Event::PointerButton { pos, .. } = event else {
                return false;
            };
            bounds
                .iter()
                .any(|bounds| contains(*bounds, surface_point(*pos)))
        })
    })
}

pub(super) fn contains(bounds: crate::render_model::UiRect, point: TextSurfacePoint) -> bool {
    point.x >= bounds.x
        && point.x <= bounds.x.saturating_add(bounds.width as i32)
        && point.y >= bounds.y
        && point.y <= bounds.y.saturating_add(bounds.height as i32)
}

pub(super) fn surface_point(point: egui::Pos2) -> crate::text_surface::TextSurfacePoint {
    TextSurfacePoint::new(point.x.round() as i32, point.y.round() as i32)
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
