use super::super::super::tab_strip_proposal_port::{
    TabStripProposal, TabStripProposalOperation, TabStripProposalPort, TabStripProposalPortError,
    TabStripProposalPortHandle,
};

use super::super::{
    TabStripDragState, TabStripRetainedError, TabStripRetainedState, TabStripRouteTable,
};

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

use std::cell::{Cell, RefCell};

use std::rc::Rc;

use std::sync::Arc;

struct RecordingPort {
    operations: Rc<RefCell<Vec<RecordedOperation>>>,
    reject_cancel: Rc<Cell<bool>>,
}

struct RecordedOperation {
    kind: &'static str,
    correlation: TabStripCorrelation,
    target: Option<TabStripTabTarget>,
}

#[test]
fn rejected_origin_cancel_preserves_drag_until_retry_succeeds() {
    let old_operations = Rc::new(RefCell::new(Vec::<RecordedOperation>::new()));
    let reject_cancel = Rc::new(Cell::new(true));
    let new_operations = Rc::new(RefCell::new(Vec::<RecordedOperation>::new()));
    let mut state = state_with_port(Some(port(
        Rc::clone(&old_operations),
        Rc::clone(&reject_cancel),
    )));
    state.bind_drag_origin();
    state.port = Some(port(Rc::clone(&new_operations), Rc::new(Cell::new(false))));
    assert!(matches!(
        state.suspend_interaction(),
        Err(TabStripRetainedError::Port(
            TabStripProposalPortError::Rejected
        ))
    ));
    assert!(state.drag.is_some());
    assert!(
        state
            .drag
            .as_ref()
            .is_some_and(|drag| drag.origin.is_some())
    );
    assert!(new_operations.borrow().is_empty());
    reject_cancel.set(false);
    state.suspend_interaction().expect("cancel retry");
    assert!(state.drag.is_none());
    state
        .suspend_interaction()
        .expect("idempotent cancellation");
    assert!(new_operations.borrow().is_empty());
    let old_operations = old_operations.borrow();
    assert_eq!(old_operations.len(), 1);
    let old_operation = &old_operations[0];
    assert_eq!(old_operation.kind, "cancel");
    assert_eq!(
        old_operation.correlation,
        TabStripCorrelation::from_opaque_bytes(b"origin-correlation"),
    );
}

#[path = "tests/port_current_origin.rs"]
mod port_current_origin;
use port_current_origin::{port, state_with_port};
