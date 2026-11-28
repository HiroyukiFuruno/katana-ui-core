#![cfg(feature = "egui")]

use katana_ui_core::atom::{TextArea, TextAreaEvent};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootEventTransport, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, KucRootEventBatchForwarder, TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::UiStateId;
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use std::{cell::RefCell, rc::Rc};

struct Forwarder;
impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        _: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        Ok(())
    }
}

struct Fixture {
    context: egui::Context,
    root: EguiTextCommandSurfaceHostRoot,
    events: Rc<RefCell<Vec<TextSurfaceEvent>>>,
    foreign_value: String,
    last_selection: Option<(usize, usize)>,
    last_value: Option<String>,
}

fn presentation(
    binding: &str,
    value: &str,
    selection: (usize, usize),
) -> EguiTextCommandSurfacePresentation {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("Document").value(value),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1280, 720),
    ));
    let mut text = TextSurfacePresentation::from_props(surface.props());
    text.accessibility_label = "Document".into();
    text.selection_start = selection.0;
    text.selection_end = selection.1;
    text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new(format!("focus-{binding}")),
        true,
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new(binding)),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

fn lease(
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
    fn new(value: &str, selection: (usize, usize)) -> Self {
        Self::from_presentation(presentation("document-a", value, selection))
    }

    fn from_presentation(value: EguiTextCommandSurfacePresentation) -> Self {
        let events = Rc::new(RefCell::new(Vec::new()));
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, value, events.clone()))
            .expect("root");
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut fixture = Self {
            context,
            root,
            events,
            foreign_value: String::new(),
            last_selection: None,
            last_value: None,
        };
        fixture.frame(Vec::new());
        fixture.frame(Vec::new());
        fixture
    }

    fn capture_accesskit(&mut self, full: &egui::FullOutput) {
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

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.frame_with_foreign_focus(events, false)
    }

    fn frame_with_discard(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.frame_internal(events, false, true)
    }

    fn frame_with_sizing(&mut self, events: Vec<egui::Event>) -> Vec<TextSurfaceEvent> {
        self.events.borrow_mut().clear();
        let mut frame = None;
        let mut full = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                ui.scope_builder(egui::UiBuilder::new().sizing_pass().invisible(), |ui| {
                    frame = Some(self.root.show(ui).expect("sizing show"));
                });
            },
        );
        self.capture_accesskit(&full);
        full.textures_delta.clear();
        let frame = frame.expect("sizing frame");
        frame
            .forward_events_once(&mut Forwarder)
            .expect("sizing once");
        self.events.borrow().clone()
    }

    fn frame_with_foreign_focus(
        &mut self,
        events: Vec<egui::Event>,
        focus_foreign: bool,
    ) -> Vec<TextSurfaceEvent> {
        self.frame_internal(events, focus_foreign, false)
    }

    fn frame_internal(
        &mut self,
        events: Vec<egui::Event>,
        focus_foreign: bool,
        discard_first: bool,
    ) -> Vec<TextSurfaceEvent> {
        self.events.borrow_mut().clear();
        let mut frame = None;
        let mut passes = 0;
        let mut full = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 720.0),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                frame = Some(self.root.show(ui).expect("show"));
                if focus_foreign {
                    let foreign = ui.add(
                        egui::TextEdit::singleline(&mut self.foreign_value)
                            .id_salt("foreign-text-input"),
                    );
                    foreign.request_focus();
                } else {
                    let _ = ui.button("Next control");
                }
                if discard_first && passes == 0 {
                    ui.ctx().request_discard("IME terminal retry");
                }
                passes += 1;
            },
        );
        if discard_first {
            assert_eq!(2, passes, "egui retries the discarded input pass");
        }
        self.capture_accesskit(&full);
        full.textures_delta.clear();
        let frame = frame.expect("frame");
        frame.forward_events_once(&mut Forwarder).expect("once");
        assert!(frame.forward_events_once(&mut Forwarder).is_err());
        self.events.borrow().clone()
    }
}

fn key(key: egui::Key) -> Vec<egui::Event> {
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

fn changed_values(events: &[TextSurfaceEvent]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) => Some(value.as_str()),
            _ => None,
        })
        .collect()
}

fn preedit(text: &str) -> egui::Event {
    egui::Event::Ime(egui::ImeEvent::Preedit {
        text: text.into(),
        active_range_chars: None,
    })
}

#[path = "egui_root_editing_issue_contract/navigation.rs"]
mod navigation;

#[path = "egui_root_editing_issue_contract/input_policy.rs"]
mod input_policy;

#[path = "egui_root_editing_issue_contract/ime_binding.rs"]
mod ime_binding;

#[path = "egui_root_editing_issue_contract/deletion.rs"]
mod deletion;
