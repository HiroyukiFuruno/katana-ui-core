use super::search_support::*;

use super::support::*;

use super::*;

pub(super) fn assert_search_leaf_forwarded_once(
    leaf: &str,
    frame: &SanitizedDocumentRootFrame,
    forwarder: &mut RecordingForwarder,
) {
    assert_eq!(
        frame.output.events().event_cardinality(),
        0,
        "{leaf}: root batch must not duplicate the sanitized physical search event"
    );
    assert_eq!(
        frame.search_events.borrow().as_ref().map_or(0, Vec::len),
        1,
        "{leaf}: exactly one sanitized search receipt must be retained"
    );
    let receipt = frame
        .forward_events_once(forwarder)
        .unwrap_or_else(|error| panic!("{leaf}: forwarding failed: {error:?}"));
    assert_eq!(
        receipt.event_cardinality(),
        1,
        "{leaf}: receipt cardinality"
    );
    assert_eq!(forwarder.calls, 1, "{leaf}: outer forwarder calls");

    for (name, debug) in [
        ("frame", format!("{frame:?}")),
        (
            "transport",
            forwarder
                .transport_debug
                .clone()
                .expect("forwarder captured transport Debug"),
        ),
        ("receipt", format!("{receipt:?}")),
    ] {
        for forbidden in ["日本語", "置換後", "⭐️", "👩‍💻", "かな", "opaque payload"]
        {
            assert!(
                !debug.contains(forbidden),
                "{leaf}: {name} Debug leaked `{forbidden}`: {debug}"
            );
        }
    }
    assert_eq!(
        frame.forward_events_once(forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed),
        "{leaf}: replay must be AlreadyConsumed"
    );
    assert_eq!(
        forwarder.calls, 1,
        "{leaf}: replay changed outer forwarding"
    );
}

pub(super) type SearchTextEvents = Rc<RefCell<Vec<(SanitizedSearchTextOperation, String)>>>;

pub(super) type SearchUnitEvents = Rc<RefCell<Vec<SanitizedSearchUnitOperation>>>;

#[path = "search_support_tail/unit_input_recorders.rs"]
mod unit_input_recorders;
pub(super) use unit_input_recorders::{
    accesskit_click, input_with_recorders_and_unit_targets,
    input_with_recorders_and_unit_targets_and_state, recorded_search_case, run_unit_operation_case,
};
