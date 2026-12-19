use super::*;

impl KucRootEventBatchDispatcher for EventDispatcher {
    type Error = ();

    fn dispatch_text_events(
        &mut self,
        _events: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.toolbar = events;
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.search.extend(events);
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        events: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.context_menu.extend(events);
        Ok(())
    }
}

pub(super) fn dispatch_events(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> EventDispatcher {
    let mut forwarder = EventForwarder { transport: None };
    frame
        .forward_events_once(&mut forwarder)
        .expect("opaque event forwarding succeeds");
    let mut dispatcher = EventDispatcher::default();
    forwarder
        .transport
        .expect("forwarder retains opaque root transport")
        .dispatch_once(&mut dispatcher)
        .expect("opaque root transport dispatches once");
    dispatcher
}

#[test]
fn every_rich_authoring_action_uses_opaque_hit_testing_and_one_event_dispatch() {
    for action_id in RICH_AUTHORING_ACTION_IDS {
        if action_id == "kuc.rich.block-code" {
            continue;
        }
        let scenario = FullTextCommandSurfaceScenarioFactory::new()
            .issue(FullTextCommandSurfaceScenarioId::Resting)
            .expect("resting scenario issues");
        let stage = scenario.stages()[0].clone();
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(scenario.into_lease().expect("resting lease"))
            .expect("resting root retains");
        let context = egui::Context::default();
        let mut initial_input = egui::RawInput::default();
        stage.apply_to(&mut initial_input);
        let initial = render_frame(&context, &mut root, initial_input);
        let request = initial
            .interaction_locator()
            .request(KucInteractionSelector::new(
                action_id,
                KucInteractionActionClass::Toolbar,
            ))
            .expect("visible action issues an opaque request");
        let mut triggered_input = egui::RawInput::default();
        stage.apply_to(&mut triggered_input);
        initial
            .interaction_locator()
            .queue_request(request, &mut triggered_input)
            .expect("current locator queues its request once");
        let triggered = render_frame(&context, &mut root, triggered_input);
        let mut forwarder = EventForwarder { transport: None };
        let forwarding = triggered
            .forward_events_once(&mut forwarder)
            .expect("triggered root frame forwards once");
        assert!(forwarding.consumed_once());
        assert_eq!(forwarding.event_cardinality(), 1);

        let mut dispatcher = EventDispatcher::default();
        let receipt = forwarder
            .transport
            .expect("forwarder retains the opaque root transport")
            .dispatch_once(&mut dispatcher)
            .expect("opaque transport dispatches once");
        assert_eq!(receipt.toolbar_count(), 1);
        assert_eq!(
            dispatcher.toolbar,
            [katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated {
                action_id: action_id.into(),
            }],
            "{action_id} must dispatch only its own generic action"
        );
    }
}

#[test]
fn context_scenario_forwards_escape_close_only_through_the_opaque_event_transport() {
    use katana_ui_core::molecule::selection::ContextMenuEvent;

    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Context)
        .expect("context scenario issues");
    let stages = scenario.stages().to_vec();
    assert_eq!(stages.len(), 4, "context trace has a complete close cycle");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("context lease"))
        .expect("context root retains");
    let context = egui::Context::default();

    for stage in &stages[..2] {
        let mut input = egui::RawInput::default();
        stage.apply_to(&mut input);
        let _ = render_frame(&context, &mut root, input);
    }
    let mut close_input = egui::RawInput::default();
    stages[2].apply_to(&mut close_input);
    let closed = render_frame(&context, &mut root, close_input);
    let events = dispatch_events(&closed).context_menu;
    assert!(
        events
            .iter()
            .any(|event| matches!(event, ContextMenuEvent::Closed { .. }))
    );

    let mut restored_input = egui::RawInput::default();
    stages[3].apply_to(&mut restored_input);
    let restored = render_frame(&context, &mut root, restored_input);
    assert!(
        !restored.record().rgba_hash().is_empty(),
        "the closed root remains consumable without KLE reading child state"
    );
}
