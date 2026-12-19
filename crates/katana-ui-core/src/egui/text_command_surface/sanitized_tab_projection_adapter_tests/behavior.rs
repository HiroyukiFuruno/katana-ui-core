#[test]
fn unknown_structural_widget_ids_fail_closed_for_tab_and_group_events() {
    let projection = selectable_projection();
    let (_, routes) = projection_to_state(&projection);

    assert!(
        routes
            .route_event(&CloseableTabStripEvent::TabSelected {
                tab_id: CloseableTabId::new("stale-tab-widget"),
            })
            .is_none()
    );
    assert!(
        routes
            .route_event(&CloseableTabStripEvent::GroupCollapseChanged {
                group_id: CloseableTabGroupId::new("stale-group-widget"),
                collapsed: true,
            })
            .is_none()
    );
    assert!(
        routes
            .route_event(&CloseableTabStripEvent::TabCloseRequested {
                tab_id: CloseableTabId::new("stale-tab-widget"),
            })
            .is_none()
    );
}

#[test]
fn closed_route_events_and_public_declarations_hide_targets_and_widget_ids() {
    let projection = selectable_projection();
    let (_, routes) = projection_to_state(&projection);
    let event = routes
        .route_event(&CloseableTabStripEvent::TabSelected {
            tab_id: CloseableTabId::new("sanitized-tab-0-1"),
        })
        .expect("recognized internal route produces a closed event");

    let debug = format!("{event:?}");
    assert_eq!(debug, "SanitizedTabProjectionClosedEvent(..)");
    assert!(!debug.contains("de"));
    assert!(!debug.contains("sanitized-tab"));
    event.read_for_transport();
    assert!(matches!(
        &event,
        SanitizedTabProjectionClosedEvent::TabActivated(target)
            if format!("{target:?}") == "SanitizedRoutedTabTarget(..)"
    ));

    let source = include_str!("../sanitized_tab_projection_adapter.rs");
    let production_source = source.split("#[cfg(test)]").next().unwrap_or(source);
    for forbidden_public_declaration in [
        "pub enum SanitizedTabProjectionClosedEvent",
        "pub struct SanitizedRoutedTabTarget",
        "pub struct SanitizedRoutedGroupTarget",
    ] {
        assert!(
            !production_source.contains(forbidden_public_declaration),
            "closed routing leaked a public declaration: {forbidden_public_declaration}"
        );
    }
    assert!(!production_source.contains("CloseTab"));
    assert!(!production_source.contains("TabClosed"));
}

const NESTED_HIGH_ORDER: u32 = 30;

const NESTED_HIGH_TARGET_BYTE: u8 = 3;

const NESTED_LOW_TARGET_BYTE: u8 = 4;

const NESTED_LOW_ORDER: u32 = 10;

#[path = "behavior/nested_parent.rs"]
mod nested_parent;
