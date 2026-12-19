use super::super::types::SearchTracePhase;

use super::super::{
    KucInteractionLocatorError, KucInteractionRequestError, KucOpaqueSearchTraceContinuation,
    KucSearchTraceContinuationError as TraceError,
};

use super::common::{
    KUC_SEARCH_TRACE_FRAME_CLOSE, KUC_SEARCH_TRACE_FRAME_COMMIT, KUC_SEARCH_TRACE_FRAME_FOCUS,
    KUC_SEARCH_TRACE_FRAME_NEXT, KUC_SEARCH_TRACE_FRAME_PREEDIT, KUC_SEARCH_TRACE_FRAME_PREVIOUS,
    KUC_SEARCH_TRACE_FRAME_QUERY, KUC_SEARCH_TRACE_FRAME_VERIFY, search_locator_for_continue,
};

#[test]
fn search_trace_verifies_closed_state() {
    let mut input = egui::RawInput::default();
    let mut step = search_locator_for_continue("root", KUC_SEARCH_TRACE_FRAME_QUERY, false, false)
        .begin_search_trace()
        .expect("search trace starts from query");
    assert_eq!(
        step.apply_to_raw_input_once(&mut egui::RawInput::default()),
        Ok(())
    );
    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_FOCUS,
            true,
            true,
        ))
        .expect("search preedit")
        .expect("preedit phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));
    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_PREEDIT,
            true,
            true,
        ))
        .expect("search commit")
        .expect("commit phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));
    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_COMMIT,
            true,
            true,
        ))
        .expect("search next")
        .expect("next phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));
    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_NEXT,
            true,
            true,
        ))
        .expect("search previous")
        .expect("previous phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));
    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_PREVIOUS,
            true,
            true,
        ))
        .expect("search close")
        .expect("close phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));

    step = step
        .advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_CLOSE,
            true,
            false,
        ))
        .expect("search verification")
        .expect("verify-closed phase");
    assert_eq!(step.apply_to_raw_input_once(&mut input), Ok(()));

    assert!(matches!(
        step.advance(&search_locator_for_continue(
            "root",
            KUC_SEARCH_TRACE_FRAME_VERIFY,
            true,
            false
        )),
        Ok(None)
    ));
}

#[path = "search_trace/search_trace_rejects_frame.rs"]
mod search_trace_rejects_frame;

#[path = "search_trace/continuation.rs"]
mod continuation;
