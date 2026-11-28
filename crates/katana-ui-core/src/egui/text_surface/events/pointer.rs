use crate::egui::text_surface::gutter_interaction::gutter_pointer_events;
use crate::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceEvent, TextSurfaceFrameRecord, TextSurfaceLayout,
    TextSurfaceLayoutAction,
};

pub(super) fn pointer_events(
    ui: &egui::Ui,
    response: &egui::Response,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    frame: &TextSurfaceFrameRecord,
) -> Vec<TextSurfaceEvent> {
    let Some(pointer_position) = response.interact_pointer_pos() else {
        return Vec::new();
    };
    let point = super::surface_point(pointer_position);
    if secondary_pointer_hit(ui, response, pointer_position) {
        return surface
            .apply_action(TextSurfaceAction::RequestContextTarget {
                selection: frame.selection.range,
            })
            .events;
    }
    primary_pointer_events(ui, response, surface, layout, frame, point)
}

fn primary_pointer_events(
    ui: &egui::Ui,
    response: &egui::Response,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    frame: &TextSurfaceFrameRecord,
    point: crate::text_surface::TextSurfacePoint,
) -> Vec<TextSurfaceEvent> {
    if response.clicked() {
        if let Some(events) = gutter_pointer_events(surface, frame, point) {
            return events;
        }
        return pointer_press_events(ui, surface, layout, point, false);
    }
    if response.drag_started() {
        return pointer_press_events(ui, surface, layout, point, true);
    }
    if response.dragged() {
        return surface
            .apply_layout_action(layout, TextSurfaceLayoutAction::PointerDrag { point })
            .events;
    }
    if response.drag_stopped() {
        return surface
            .apply_layout_action(layout, TextSurfaceLayoutAction::PointerRelease)
            .events;
    }
    Vec::new()
}

fn pointer_press_events(
    ui: &egui::Ui,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    point: crate::text_surface::TextSurfacePoint,
    drag_started: bool,
) -> Vec<TextSurfaceEvent> {
    let press = if drag_started {
        ui.input(|input| input.pointer.press_origin())
            .map(super::surface_point)
            .unwrap_or(point)
    } else {
        point
    };
    let extend_selection = ui.ctx().input(|input| input.modifiers.shift);
    let mut events = surface
        .apply_layout_action(
            layout,
            TextSurfaceLayoutAction::PointerPress {
                point: press,
                extend_selection,
            },
        )
        .events;
    if drag_started {
        events.extend(
            surface
                .apply_layout_action(layout, TextSurfaceLayoutAction::PointerDrag { point })
                .events,
        );
    }
    events
}

pub(super) fn secondary_pointer_hit(
    ui: &egui::Ui,
    response: &egui::Response,
    pointer_position: egui::Pos2,
) -> bool {
    ui.input(|input| {
        let pointer = &input.pointer;
        let secondary = pointer.secondary_clicked()
            || pointer.secondary_pressed()
            || pointer.secondary_released();
        secondary && response.rect.contains(pointer_position)
    })
}
