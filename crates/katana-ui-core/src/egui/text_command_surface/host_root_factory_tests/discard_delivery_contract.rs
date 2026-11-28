const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(320.0, 180.0);

use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootEventTransport,
    KucGlobalAction, KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::text_surface::TextSurfaceEvent;

const DOCUMENT_LABEL: &str = "Discard delivery document";

#[derive(Default)]
pub(super) struct RecordingForwarder {
    pub(super) text_events: Vec<TextSurfaceEvent>,
    pub(super) global_events: Vec<crate::egui::text_command_surface::KucGlobalActionEvent>,
    pub(super) batches: usize,
}

impl KucRootEventBatchForwarder for RecordingForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.batches = self.batches.saturating_add(1);
        transport.dispatch_once(self).map_err(|_| ())?;
        Ok(())
    }
}

impl KucRootEventBatchDispatcher for RecordingForwarder {
    type Error = ();

    fn dispatch_global_action_events(
        &mut self,
        events: Vec<crate::egui::text_command_surface::KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        self.global_events.extend(events);
        Ok(())
    }

    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.text_events.extend(events);
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

pub(super) fn root() -> EguiTextCommandSurfaceHostRoot {
    let mut initial = presentation();
    initial.text.accessibility_label = DOCUMENT_LABEL.to_owned();
    EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(
                1,
                b"discard-delivery",
                initial,
                TextCommandSurfaceStyle::standard().expect("style"),
            )
            .expect("token"),
        )
        .expect("root")
}

fn global_root() -> EguiTextCommandSurfaceHostRoot {
    let mut initial = presentation();
    initial.text.accessibility_label = DOCUMENT_LABEL.to_owned();
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"discard-global-delivery",
        initial,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let action = KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"discard-global-target"),
        "Discard global action",
        KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::COMMAND),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None))
                .with_global_actions(KucGlobalActionsProjection::shortcut_only().action(action)),
        )
        .expect("root")
}

#[test]
fn discarded_global_shortcut_is_delivered_once_from_the_confirmed_public_root_frame() {
    let context = egui::Context::default();
    let mut root = global_root();
    let _ = run_frame(&context, &mut root, Vec::new(), false);
    let (_, confirmed) = run_frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
        true,
    );

    let mut forwarder = RecordingForwarder::default();
    root.forward_global_events_once(&confirmed, &mut forwarder)
        .expect("confirmed frame forwards global event");
    assert_eq!(forwarder.global_events.len(), 1);
    assert_eq!(
        forwarder.global_events[0].target(),
        KucGlobalActionTarget::from_opaque_bytes(b"discard-global-target")
    );
    assert!(
        root.forward_global_events_once(&confirmed, &mut forwarder)
            .is_err()
    );
    assert_eq!(forwarder.global_events.len(), 1);
}

pub(super) fn run_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    discard_first_pass: bool,
) -> (egui::FullOutput, EguiTextCommandSurfaceHostRootFrame) {
    let mut passes = 0;
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_VIEWPORT_SIZE,
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            frame = Some(root.show(ui).expect("public root frame"));
            if discard_first_pass && passes == 0 {
                ui.ctx().request_discard("discard text surface input");
            }
            passes += 1;
        },
    );
    output.textures_delta.clear();
    if discard_first_pass {
        assert_eq!(passes, 2, "egui must render a confirmed retry pass");
    }
    (output, frame.expect("confirmed frame"))
}

pub(super) fn pointer_button(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn accesskit_bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit update")
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == egui::accesskit::Role::MultilineTextInput
                && node.label() == Some(label))
            .then(|| node.bounds())
            .flatten()
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("document bounds")
}
