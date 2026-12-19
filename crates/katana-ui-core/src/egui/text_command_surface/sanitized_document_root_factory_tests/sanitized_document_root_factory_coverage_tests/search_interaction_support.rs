fn accesskit_bounds(
    output: &egui::FullOutput,
    role: egui::accesskit::Role,
    label: &str,
) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == role && node.label() == Some(label)).then(|| node.bounds())
            })
        })
        .flatten()
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("current output contains the requested control bounds")
}

fn accesskit_button(
    output: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::Rect) {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then(|| {
                        node.bounds().map(|bounds| {
                            (
                                *node_id,
                                egui::Rect::from_min_max(
                                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                                ),
                            )
                        })
                    })
                    .flatten()
            })
        })
        .expect("current output contains the requested button node")
}

fn assert_search_leaf_forwarded_once(
    leaf: &str,
    frame: &SanitizedDocumentRootFrame,
    forwarder: &mut RecordingForwarder,
) {
    assert_eq!(
        frame.output.events().event_cardinality(),
        0,
        "{leaf}: root batch must not contain a raw search event"
    );
    assert_eq!(
        frame.search_events.borrow().as_ref().map_or(0, Vec::len),
        1,
        "{leaf}: exactly one sanitized search receipt must be retained"
    );
    let receipt = frame
        .forward_events_once(forwarder)
        .expect("sanitized search leaf forwarding must succeed");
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

type SearchTextEvents = Rc<RefCell<Vec<(SanitizedSearchTextOperation, String)>>>;

type SearchUnitEvents = Rc<RefCell<Vec<SanitizedSearchUnitOperation>>>;

fn recorded_search_case() -> (
    egui::Context,
    super::SanitizedDocumentRoot,
    SearchTextEvents,
    SearchUnitEvents,
) {
    let text_events = Rc::new(RefCell::new(Vec::new()));
    let unit_events = Rc::new(RefCell::new(Vec::new()));
    let root = SanitizedDocumentRootFactory::new()
        .retain(input_with_recorders(
            1,
            text_events.clone(),
            unit_events.clone(),
        ))
        .expect("retain succeeds");
    let context = egui::Context::default();
    context.enable_accesskit();
    (context, root, text_events, unit_events)
}

#[path = "search_interaction_support/unit_run_search.rs"]
mod unit_run_search;
use unit_run_search::{
    accesskit_click, coverage_click_search_point, input_with_recorders_and_unit_targets,
    input_with_recorders_and_unit_targets_and_state, run_search_root_frame,
    run_unit_operation_case,
};
