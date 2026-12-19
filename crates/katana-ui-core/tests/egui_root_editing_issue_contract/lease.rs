use super::*;

pub(super) fn lease(
    revision: u64,
    presentation: EguiTextCommandSurfacePresentation,
    events: Rc<RefCell<Vec<TextSurfaceEvent>>>,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"editing-issue-contract",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceHostProjectionLease::new(token, move |batch: KucRootEventBatchContext| {
        events.borrow_mut().extend_from_slice(batch.text_events());
        Ok(None)
    })
}

impl Fixture {
    pub(super) fn capture_accesskit(&mut self, full: &egui::FullOutput) {
        let Some(update) = &full.platform_output.accesskit_update else {
            return;
        };
        if let Some((_, node)) = update
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some("Document"))
        {
            self.last_value = node.value().map(str::to_owned);
            self.last_selection = node.text_selection().map(|selection| {
                (
                    selection.anchor.character_index,
                    selection.focus.character_index,
                )
            });
        }
    }
}

pub(super) fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .collect()
}

pub(super) fn changed_values(events: &[TextSurfaceEvent]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => Some(value.as_str()),
            _ => None,
        })
        .collect()
}

pub(super) fn preedit(text: &str) -> egui::Event {
    egui::Event::Ime(egui::ImeEvent::Preedit {
        text: text.into(),
        active_range_chars: None,
    })
}
