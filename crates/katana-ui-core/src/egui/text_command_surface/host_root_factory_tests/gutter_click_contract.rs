use super::super::*;
use super::{input_actions::node, navigation_contract::frame};
use crate::atom::TextArea;
use crate::egui::text_command_surface::root::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::molecule::selection::ContextMenuEvent;
use crate::render_model::UiTextSpan;
use crate::text_surface::{
    TextSurfaceAutomaticGutterPresentation, TextSurfaceEvent, TextSurfacePresentation,
    TextSurfaceProps, TextSurfaceViewport,
};
use std::{cell::RefCell, rc::Rc};
const DOCUMENT_ROWS: usize = 240;
const TEXT_VIEWPORT_WIDTH: u32 = 320;
const TEXT_VIEWPORT_HEIGHT: u32 = 180;

struct Probe(Rc<RefCell<Vec<TextSurfaceEvent>>>);
impl KucRootEventBatchDispatcher for Probe {
    type Error = ();
    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        self.0.borrow_mut().extend(events);
        Ok(())
    }
    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_floating_events(&mut self, _: Vec<FloatingCommandToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(&mut self, _: Vec<ContextMenuEvent>) -> Result<(), ()> {
        Ok(())
    }
}
impl KucRootEventBatchForwarder for Probe {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}
fn collect(record: EguiTextCommandSurfaceHostRootFrame) -> Vec<TextSurfaceEvent> {
    let log = Rc::new(RefCell::new(Vec::new()));
    record
        .forward_events_once(&mut Probe(log.clone()))
        .expect("delivery");
    log.borrow().clone()
}
fn root(readonly: bool) -> EguiTextCommandSurfaceHostRoot {
    let source = "日本語 row\n".repeat(DOCUMENT_ROWS);
    let props = TextSurfaceProps::new(
        TextArea::new("gutter-root")
            .value(source)
            .readonly(readonly),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, TEXT_VIEWPORT_WIDTH, TEXT_VIEWPORT_HEIGHT),
    );
    let mut text = TextSurfacePresentation::from_props(&props);
    text.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"gutter-root",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(EguiTextCommandSurfaceHostProjectionLease::new(
            token,
            |_| Ok(None),
        ))
        .expect("root")
}
fn position(full: &egui::FullOutput, label: &str) -> egui::Pos2 {
    let (_, bounds) = node(full, label);
    egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    )
}
fn button(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
fn rows(events: &[TextSurfaceEvent]) -> Vec<usize> {
    events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::GutterRowActivated { logical_row } => Some(*logical_row),
            _ => None,
        })
        .collect()
}
fn assert_no_edit(events: &[TextSurfaceEvent]) {
    assert!(!events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(_)
            | TextSurfaceEvent::SelectionChanged { .. }
            | TextSurfaceEvent::HistoryRequested(_)
    )));
}

#[test]
fn public_root_gutter_click_is_release_once_and_independent_clicks_are_not_deduplicated() {
    for readonly in [false, true] {
        let ctx = egui::Context::default();
        let mut root = root(readonly);
        let (_, initial) = frame(&ctx, &mut root, vec![]);
        let second = position(&initial, "2");
        for expected in [1, 1] {
            let hovered =
                collect(frame(&ctx, &mut root, vec![egui::Event::PointerMoved(second)]).0);
            assert!(rows(&hovered).is_empty());
            assert_no_edit(&hovered);
            let pressed = collect(frame(&ctx, &mut root, vec![button(second, true)]).0);
            assert!(rows(&pressed).is_empty());
            assert_no_edit(&pressed);
            let released = collect(frame(&ctx, &mut root, vec![button(second, false)]).0);
            assert_eq!(rows(&released), vec![expected]);
            assert_no_edit(&released);
        }
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let third = position(&full, "3");
        frame(&ctx, &mut root, vec![egui::Event::PointerMoved(third)]);
        frame(&ctx, &mut root, vec![button(third, true)]);
        assert_eq!(
            rows(&collect(
                frame(&ctx, &mut root, vec![button(third, false)]).0
            )),
            vec![2]
        );
    }
}
#[test]
fn public_root_gutter_rejects_cancel_outside_release_and_drag() {
    for kind in ["cancel", "outside", "drag"] {
        let ctx = egui::Context::default();
        let mut root = root(false);
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let origin = position(&full, "2");
        frame(&ctx, &mut root, vec![egui::Event::PointerMoved(origin)]);
        frame(&ctx, &mut root, vec![button(origin, true)]);
        let destination = if kind == "drag" {
            egui::pos2(origin.x + 100.0, origin.y + 100.0)
        } else {
            egui::pos2(-10.0, -10.0)
        };
        let event = if kind == "cancel" {
            egui::Event::PointerGone
        } else {
            egui::Event::PointerMoved(destination)
        };
        assert!(rows(&collect(frame(&ctx, &mut root, vec![event]).0)).is_empty());
        assert!(
            rows(&collect(
                frame(&ctx, &mut root, vec![button(destination, false)]).0
            ))
            .is_empty()
        );
    }
}
