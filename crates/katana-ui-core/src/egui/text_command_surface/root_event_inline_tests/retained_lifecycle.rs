struct LifecycleDispatcher {
    calls: Vec<&'static str>,
    effect_calls: usize,
    effect_failed: bool,
}

impl KucRootEventBatchDispatcher for LifecycleDispatcher {
    type Error = &'static str;

    fn dispatch_text_events(&mut self, _events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.calls.push("text");
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls.push("toolbar");
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls.push("floating");
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.calls.push("search");
        assert!(events.iter().any(|event| matches!(
            event,
            CommandChromeSearchEvent::Strip {
                event: crate::molecule::structured::SearchControlStripEvent::SearchQueryChanged(value)
            } if value == "needle⭐️"
        )));
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.calls.push("context-menu");
        Ok(())
    }

    fn consume_opaque_host_effect_batch(
        &mut self,
        effect_batch: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        self.calls.push("effect");
        self.effect_calls += 1;
        let result = effect_batch.consume_once();
        if self.effect_failed {
            return Err(KucOpaqueHostEffectError);
        }
        result
    }
}

impl KucRootEventBatchForwarder for LifecycleDispatcher {
    type Error = EguiTextCommandSurfaceRootEventBatchDispatchError<&'static str>;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ())
    }
}

#[test]
fn retained_root_routes_actual_search_payload_after_forwarding_and_consumes_effect_once()
-> Result<(), Box<dyn std::error::Error>> {
    let mut fixture = super::retained_lifecycle_fixture::RetainedSearchFixture::new()?;
    let frame = fixture.query_frame()?;
    let router_seen_query = &fixture.router_seen_query;
    let host_mutations = &fixture.host_mutations;
    assert_eq!(router_seen_query.borrow().as_deref(), Some("needle⭐️"));
    assert_eq!(host_mutations.get(), 0);

    let mut dispatcher = LifecycleDispatcher {
        calls: Vec::new(),
        effect_calls: 0,
        effect_failed: false,
    };
    assert!(frame.forward_events_once(&mut dispatcher).is_ok());
    assert_eq!(
        dispatcher.calls,
        vec![
            "text",
            "toolbar",
            "floating",
            "search",
            "context-menu",
            "effect"
        ]
    );
    assert_eq!(dispatcher.effect_calls, 1);
    assert_eq!(host_mutations.get(), 1);
    assert!(frame.forward_events_once(&mut dispatcher).is_err());
    assert_eq!(dispatcher.effect_calls, 1);
    assert_eq!(host_mutations.get(), 1);

    let failing_effect = KucOpaqueHostEffectBatch::from_handler(|| Err(KucOpaqueHostEffectError));
    let mut failing_dispatcher = LifecycleDispatcher {
        calls: Vec::new(),
        effect_calls: 0,
        effect_failed: true,
    };
    assert!(
        failing_dispatcher
            .consume_opaque_host_effect_batch(failing_effect)
            .is_err()
    );
    assert_eq!(failing_dispatcher.calls, vec!["effect"]);

    Ok(())
}
