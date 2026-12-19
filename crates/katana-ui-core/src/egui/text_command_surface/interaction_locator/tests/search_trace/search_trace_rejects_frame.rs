use super::*;

#[test]
fn search_trace_rejects_frame_gaps_and_missing_control_routes() {
    let wrong_root = KucOpaqueSearchTraceContinuation {
        root_identity: "root".to_owned(),
        frame_serial: KUC_SEARCH_TRACE_FRAME_QUERY,
        phase: SearchTracePhase::Preedit,
        applied: true,
    };
    assert!(matches!(
        wrong_root.advance(&search_locator_for_continue(
            "other",
            KUC_SEARCH_TRACE_FRAME_FOCUS,
            true,
            true,
        )),
        Err(TraceError::RootMismatch)
    ));

    let discontinuous = KucOpaqueSearchTraceContinuation {
        root_identity: "root".to_owned(),
        frame_serial: KUC_SEARCH_TRACE_FRAME_QUERY,
        phase: SearchTracePhase::Preedit,
        applied: true,
    };
    assert!(matches!(
        discontinuous.advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_PREEDIT,
            true,
            true,
        )),
        Err(TraceError::FrameDiscontinuity)
    ));

    let missing_next = KucOpaqueSearchTraceContinuation {
        root_identity: "root".to_owned(),
        frame_serial: KUC_SEARCH_TRACE_FRAME_QUERY,
        phase: SearchTracePhase::Commit,
        applied: true,
    };
    assert!(matches!(
        missing_next.advance(&super::super::common::locator(
            "root",
            KUC_SEARCH_TRACE_FRAME_FOCUS,
            Vec::new(),
        )),
        Err(TraceError::Unavailable)
    ));

    let next_request =
        search_locator_for_continue("root", KUC_SEARCH_TRACE_FRAME_QUERY, true, true)
            .search_control_request("next")
            .expect("next request exists");
    let missing_previous = KucOpaqueSearchTraceContinuation {
        root_identity: "root".to_owned(),
        frame_serial: KUC_SEARCH_TRACE_FRAME_QUERY,
        phase: SearchTracePhase::Next(next_request),
        applied: true,
    };
    assert!(matches!(
        missing_previous.advance(&super::super::common::locator(
            "root",
            KUC_SEARCH_TRACE_FRAME_FOCUS,
            Vec::new(),
        )),
        Err(TraceError::Unavailable)
    ));

    let previous_request =
        search_locator_for_continue("root", KUC_SEARCH_TRACE_FRAME_QUERY, true, true)
            .search_control_request("previous")
            .expect("previous request exists");
    let missing_close = KucOpaqueSearchTraceContinuation {
        root_identity: "root".to_owned(),
        frame_serial: KUC_SEARCH_TRACE_FRAME_QUERY,
        phase: SearchTracePhase::Previous(previous_request),
        applied: true,
    };
    assert!(matches!(
        missing_close.advance(&super::super::common::locator(
            "root",
            KUC_SEARCH_TRACE_FRAME_FOCUS,
            Vec::new(),
        )),
        Err(TraceError::Unavailable)
    ));

    let locator = search_locator_for_continue("root", KUC_SEARCH_TRACE_FRAME_QUERY, true, true);
    locator
        .begin_search_trace()
        .expect("first search trace owns the query request");
    assert!(matches!(
        locator.begin_search_trace(),
        Err(TraceError::Interaction(
            KucInteractionLocatorError::Duplicate
        ))
    ));
}
