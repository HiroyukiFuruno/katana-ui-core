use super::ConsumerApp;

use katana_ui_core::render_model::{UiNodeKind, UiScrollAreaAxis, UiSplitPaneAxis};

use katana_ui_core::widget::molecules::{
    CloseableTabContextCommand, CloseableTabId, CloseableTabStripEvent,
};

#[test]
fn consumer_app_keeps_endpoint_closes_noop_and_non_closeable_tabs() {
    let mut right_app = ConsumerApp::new();
    right_app.add_tab("preview", "Preview");
    let right_events = right_app.close_tabs_to_right("preview");

    let mut left_app = ConsumerApp::new();
    let left_events = left_app.close_tabs_to_left("home");

    let mut fixed_app = ConsumerApp::new();
    fixed_app.add_fixed_tab("fixed", "Fixed");
    fixed_app.add_tab("logs", "Logs");
    let close_all_events = fixed_app.close_all_tabs();

    assert!(right_events.is_empty());
    assert!(left_events.is_empty());
    assert_eq!(3, right_app.tab_count());
    assert_eq!(2, left_app.tab_count());
    assert_eq!(2, fixed_app.tab_count());
    assert_eq!(2, close_all_events.len());
    assert_eq!(
        Some(&CloseableTabId::new("home")),
        fixed_app.active_tab_id()
    );
}

#[test]
fn consumer_app_observes_tab_pin_and_group_events() {
    let mut app = ConsumerApp::new();
    app.add_tab("preview", "Preview");

    let pinned = app.pin_tab("preview");
    let unpinned = app.unpin_tab("preview");
    let existing_group = app.move_tab_to_existing_group("preview", "source");
    let new_group = app.move_tab_to_new_group("preview", "review", "Review");

    assert_eq!(
        vec![CloseableTabStripEvent::TabPinChanged {
            tab_id: CloseableTabId::new("preview"),
            pinned: true
        }],
        pinned
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabPinChanged {
            tab_id: CloseableTabId::new("preview"),
            pinned: false
        }],
        unpinned
    );
    assert_eq!(
        vec![CloseableTabStripEvent::TabGroupChanged {
            tab_id: CloseableTabId::new("preview"),
            group_id: Some("source".into())
        }],
        existing_group
    );
    assert_eq!(
        vec![
            CloseableTabStripEvent::GroupCreated {
                group_id: "review".into()
            },
            CloseableTabStripEvent::TabGroupChanged {
                tab_id: CloseableTabId::new("preview"),
                group_id: Some("review".into())
            }
        ],
        new_group
    );
    assert!(!app.tab_pinned("preview"));
    assert_eq!(Some(&"review".into()), app.tab_group_id("preview"));
}

#[path = "tests/app_consumer_handles.rs"]
mod app_consumer_handles;
