use crate::egui::text_surface::OrderedKeyboardInput;
use crate::text_surface::{TextSurface, TextSurfaceHistoryOperation};

pub(super) struct OrderedHistoryInput<'a> {
    pub(super) port: &'a mut dyn super::super::KucOrderedHistoryPort,
    pub(super) deliveries: &'a mut Vec<super::super::KucOrderedHistoryDelivery>,
    pub(super) frame: u64,
    pub(super) selection_root: &'a std::sync::Arc<()>,
    pub(super) selection_visible: bool,
    pub(super) changed: &'a mut bool,
}

impl OrderedKeyboardInput for OrderedHistoryInput<'_> {
    fn before(
        &mut self,
        surface: &mut TextSurface,
        event: &egui::Event,
        event_index: usize,
    ) -> bool {
        let Some(operation) = history_operation(event) else {
            return false;
        };
        let delivery = super::super::KucOrderedHistoryDelivery::new(self.frame, event_index);
        if self.deliveries.contains(&delivery) {
            return true;
        }
        self.deliveries.push(delivery);
        let request = super::super::KucOrderedHistoryRequest::new(operation, delivery);
        let Ok(Some(mut response)) = self.port.resolve(request) else {
            return true;
        };
        let Ok((presentation, selection)) = response.take_once() else {
            return true;
        };
        if !super::super::host_root::OrderedHistorySelection::is_applicable(
            &selection,
            self.selection_root,
            self.selection_visible,
            surface,
            &presentation,
        ) {
            return true;
        }
        let _ = surface.synchronize_presentation(presentation);
        if super::super::host_root::OrderedHistorySelection::apply(
            &selection,
            self.selection_root,
            self.selection_visible,
            surface,
        )
        .is_ok()
        {
            *self.changed = true;
        }
        true
    }

    fn after(&mut self, _: &TextSurface, _: &[crate::text_surface::TextSurfaceEvent]) {}
}

fn history_operation(event: &egui::Event) -> Option<TextSurfaceHistoryOperation> {
    match event {
        egui::Event::Key {
            key: egui::Key::Z,
            pressed: true,
            modifiers,
            ..
        } if modifiers.command && modifiers.shift => Some(TextSurfaceHistoryOperation::Redo),
        egui::Event::Key {
            key: egui::Key::Z,
            pressed: true,
            modifiers,
            ..
        } if modifiers.command => Some(TextSurfaceHistoryOperation::Undo),
        _ => None,
    }
}
