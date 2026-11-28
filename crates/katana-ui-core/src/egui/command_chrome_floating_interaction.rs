use super::{
    EguiCommandChromeActionFrame, EguiCommandChromeFloatingFrameRecord,
    EguiCommandChromeFrameRecord,
};
use crate::molecule::command_chrome::{
    FloatingCommandToolbar, FloatingCommandToolbarAction, FloatingCommandToolbarCloseReason,
    FloatingCommandToolbarEvent,
};
use crate::render_model::UiRect;

pub(super) fn floating_pointer_exclusions(
    record: &EguiCommandChromeFloatingFrameRecord,
) -> Vec<UiRect> {
    let mut bounds = vec![record.panel_bounds, record.toolbar.bounds];
    if let Some(dropdown) = record.toolbar.dropdown.as_ref() {
        bounds.push(dropdown.trigger_bounds);
        bounds.push(dropdown.bounds);
        bounds.extend(dropdown.items.iter().map(|item| item.bounds));
    }
    bounds
}

pub(super) fn escape_dismiss_events(
    ui: &egui::Ui,
    floating: &mut FloatingCommandToolbar,
) -> Vec<FloatingCommandToolbarEvent> {
    let escape = ui.input(|input| {
        input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    ..
                }
            )
        })
    });
    if escape {
        floating.apply_action(FloatingCommandToolbarAction::Dismiss {
            reason: FloatingCommandToolbarCloseReason::Escape,
        })
    } else {
        Vec::new()
    }
}

pub(super) fn outside_dismiss_events(
    ui: &egui::Ui,
    floating: &mut FloatingCommandToolbar,
    record: &EguiCommandChromeFrameRecord,
) -> Option<Vec<FloatingCommandToolbarEvent>> {
    let bounds = floating.bounds_model()?;
    let panel_bounds = UiRect::new(bounds.x, bounds.y, bounds.width, bounds.height);
    let outside = ui.input(|input| {
        input.events.iter().any(|event| {
            let egui::Event::PointerButton {
                pos, pressed: true, ..
            } = event
            else {
                return false;
            };
            !floating_interaction_contains(panel_bounds, record, *pos)
        })
    });
    outside.then(|| {
        floating.apply_action(FloatingCommandToolbarAction::Dismiss {
            reason: FloatingCommandToolbarCloseReason::OutsideClick,
        })
    })
}

pub(super) fn floating_toolbar_events(
    toolbar_events: Vec<crate::molecule::command_chrome::CommandChromeToolbarEvent>,
) -> Vec<FloatingCommandToolbarEvent> {
    if toolbar_events.is_empty() {
        return Vec::new();
    }
    std::iter::once(FloatingCommandToolbarEvent::FocusRetained)
        .chain(
            toolbar_events
                .into_iter()
                .map(|event| FloatingCommandToolbarEvent::Toolbar { event }),
        )
        .collect()
}

pub(super) fn hovered_tooltip(
    ui: &egui::Ui,
    floating: &FloatingCommandToolbar,
    actions: &[EguiCommandChromeActionFrame],
) -> Option<(String, UiRect)> {
    let pointer = ui.ctx().input(|input| input.pointer.hover_pos())?;
    let action = actions
        .iter()
        .find(|action| contains_ui_rect(action.bounds, pointer))?;
    floating
        .toolbar_model()
        .actions()
        .iter()
        .find(|candidate| candidate.id().as_str() == action.action_id)
        .and_then(|candidate| candidate.tooltip_model())
        .filter(|value| !value.is_empty())
        .map(|value| (value.clone(), action.bounds))
}

fn floating_interaction_contains(
    panel_bounds: UiRect,
    record: &EguiCommandChromeFrameRecord,
    point: egui::Pos2,
) -> bool {
    contains_ui_rect(panel_bounds, point)
        || contains_ui_rect(record.bounds, point)
        || record.dropdown.as_ref().is_some_and(|dropdown| {
            contains_ui_rect(dropdown.trigger_bounds, point)
                || contains_ui_rect(dropdown.bounds, point)
                || dropdown
                    .items
                    .iter()
                    .any(|item| !item.disabled && contains_ui_rect(item.bounds, point))
        })
}

fn contains_ui_rect(bounds: UiRect, point: egui::Pos2) -> bool {
    let x = point.x.round() as i32;
    let y = point.y.round() as i32;
    x >= bounds.x
        && x < bounds.x.saturating_add_unsigned(bounds.width)
        && y >= bounds.y
        && y < bounds.y.saturating_add_unsigned(bounds.height)
}
