use super::super::keyboard::{input_event, normalize_event};
use super::super::model::EguiTextSurfaceInputPolicy;
use crate::text_surface::{TextSurface, TextSurfaceEvent, TextSurfaceLayout};

pub(crate) trait OrderedKeyboardInput {
    fn before(
        &mut self,
        surface: &mut TextSurface,
        event: &egui::Event,
        event_index: usize,
        preceding_events: &[TextSurfaceEvent],
    ) -> bool;
    fn after(&mut self, surface: &TextSurface, events: &[TextSurfaceEvent]);
}

pub(crate) struct OrderedKeyboardRouting<'a> {
    pub(crate) handler: Option<&'a mut dyn OrderedKeyboardInput>,
    pub(crate) refresh: &'a mut dyn FnMut(&TextSurface) -> Option<TextSurfaceLayout>,
}

pub(super) fn apply_keyboard(
    ui: &egui::Ui,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    input_policy: &EguiTextSurfaceInputPolicy,
    mut ordered: Option<&mut dyn OrderedKeyboardInput>,
    refresh: &mut dyn FnMut(&TextSurface) -> Option<TextSurfaceLayout>,
    mut events: Vec<TextSurfaceEvent>,
) -> Vec<TextSurfaceEvent> {
    let mut segment_start = 0;
    let mut current_layout = None;
    let mut consumed = Vec::new();
    for (index, event) in ui
        .input(|input| input.events.clone())
        .into_iter()
        .enumerate()
    {
        let event = normalize_event(event);
        let before_value = ordered
            .as_ref()
            .map(|_| surface.state().text_area.value.clone());
        if ordered
            .as_deref_mut()
            .is_some_and(|handler| handler.before(surface, &event, index, &events[segment_start..]))
        {
            consumed.push(index);
            segment_start = events.len();
        } else if !input_policy.suppresses_event(&event) {
            let produced = input_event(surface, current_layout.as_ref().unwrap_or(layout), event);
            if let Some(handler) = ordered.as_deref_mut() {
                handler.after(surface, &produced);
            }
            events.extend(produced);
        }
        if before_value.is_some_and(|value| value != surface.state().text_area.value) {
            current_layout = refresh(surface);
        }
    }
    if !consumed.is_empty() {
        ui.input_mut(|input| {
            let mut index = 0;
            input.events.retain(|_| {
                let keep = !consumed.contains(&index);
                index += 1;
                keep
            });
        });
    }
    events
}
