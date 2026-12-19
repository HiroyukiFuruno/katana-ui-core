#[test]
fn wrong_text_payload_shape_is_rejected() {
    let called = Rc::new(RefCell::new(false));
    let target = SanitizedSearchTarget::from_opaque_bytes([0x74, 0x65, 0x78, 0x74])
        .with_text_capability({
            let called = called.clone();
            move |_, _| {
                *called.borrow_mut() = true;
                Ok::<(), ()>(())
            }
        });
    let mut transport = SanitizedSearchEventTransport {
        target: SanitizedSearchRoutedTarget::from_target(&target),
        kind: SanitizedSearchEventKind::MatchCase,
        text: None,
        unit_value: Some(true),
        revision: 1,
        correlation: "correlation".to_owned(),
    };

    assert_eq!(
        transport.invoke_once(),
        Err(SanitizedSearchCapabilityRejection::WrongOperation)
    );
    assert!(!*called.borrow());
}

#[test]
fn routing_with_no_search_projection_is_closed() {
    let events = route_search_events(
        None,
        &[CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged("query".to_owned()),
        }],
        1,
        "root-id",
    )
    .expect("no projection means no routing");

    assert!(events.is_empty());
}

#[test]
fn routing_ignores_non_routed_search_event_variants() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized_presentation())
        .query_target(
            SanitizedSearchTarget::from_opaque_bytes(b"search-proxy")
                .with_text_capability(|_, _| Ok::<(), ()>(())),
        )
        .build()
        .expect("projection valid");

    let events = route_search_events(
        Some(&projection),
        &[
            CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::ReplaceModeChanged(ReplaceMode::Visible),
            },
            CommandChromeSearchEvent::Strip {
                event: SearchControlStripEvent::SearchResultPositionChanged {
                    result_count: 2,
                    active_index: Some(1),
                },
            },
        ],
        2,
        "root-id",
    )
    .expect("replace/position events are intentionally ignored");

    assert!(events.is_empty());
}

#[path = "routing/capability_once_operation.rs"]
mod capability_once_operation;
