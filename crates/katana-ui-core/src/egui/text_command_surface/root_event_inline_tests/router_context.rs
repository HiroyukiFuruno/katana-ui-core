#[test]
fn router_receives_an_empty_snapshot_when_the_frame_has_no_events() {
    let batch = EguiTextCommandSurfaceRootEventBatch::new(
        RootEventPayload {
            text: Vec::new(),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
            source_address_submissions: Vec::new(),
            ..RootEventPayload::empty()
        },
        String::new(),
    );
    let mut router = move |context: KucRootEventBatchContext| {
        assert!(context.text_events().is_empty());
        assert!(context.toolbar_events().is_empty());
        assert!(context.floating_events().is_empty());
        assert!(context.search_events().is_empty());
        assert!(context.context_menu_events().is_empty());
        assert!(
            context
                .class_dispatches()
                .iter()
                .all(|dispatch| dispatch.event_count == 0)
        );
        Ok::<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError>(None)
    };
    assert!(router.route(batch.current_context()).is_ok());
}

#[test]
fn search_event_is_detached_from_root_payload_and_counted_once() {
    let payload = RootEventPayload {
        text: Vec::new(),
        toolbar: None,
        floating: None,
        search: Some(vec![CommandChromeSearchEvent::CloseRequested]),
        context_menu: None,
        source_address_submissions: Vec::new(),
        ..RootEventPayload::empty()
    };

    let batch = EguiTextCommandSurfaceRootEventBatch::new(payload, String::new());
    let detached = batch.detach_search_events().expect("first detach succeeds");
    assert_eq!(detached.len(), 1);
    assert_eq!(batch.event_cardinality(), 0);
    assert_eq!(
        batch.detach_search_events(),
        Err(EguiTextCommandSurfaceRootEventSearchDetachError::AlreadyDetached)
    );
}

pub(super) struct CountingForwarder {
    pub(super) calls: usize,
}

#[path = "router_context/router_generic_without.rs"]
mod router_generic_without;
