use super::navigation_projection::{NavigationPort, NavigationSubmission};
use super::ordered_history_port::{KucOrderedHistoryDelivery, KucOrderedHistoryRequest};
use super::tab_strip_proposal_port::{
    TabStripProposal, TabStripProposalBatch, TabStripProposalOperation, TabStripProposalPort,
    TabStripProposalPortError,
};
use super::{NavigationActionPort, NavigationPortError, NavigationTarget, TabStripCorrelation};
use crate::text_surface::TextSurfaceHistoryOperation;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const REJECTED_NONCE: u64 = 12;

struct NavigationRecorder(Rc<RefCell<Vec<String>>>);

impl NavigationActionPort for NavigationRecorder {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError> {
        self.0.borrow_mut().push(target.as_str().to_owned());
        Ok(())
    }
}

#[test]
fn navigation_debug_redacts_target_and_expired_submission_never_calls_host() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let active = Rc::new(Cell::new(true));
    let port = NavigationPort::new(&active, NavigationRecorder(log.clone()));
    let target = NavigationTarget::new("private-navigation-target");
    let request: NavigationSubmission = port.submit(target.clone());
    assert_eq!(format!("{target:?}"), "NavigationTarget(..)");
    assert_eq!(format!("{request:?}"), "NavigationSubmission(..)");
    assert!(request.is_current());
    active.set(false);
    assert!(!request.is_current());
    assert_eq!(
        request.clone().forward(),
        Err(NavigationPortError::StaleProjection)
    );
    drop(active);
    assert!(!request.is_current());
    assert_eq!(request.forward(), Err(NavigationPortError::StaleProjection));
    assert!(log.borrow().is_empty());
}

#[test]
fn ordered_history_delivery_preserves_physical_event_identity() {
    let delivery = KucOrderedHistoryDelivery::new(41, 3);
    let request = KucOrderedHistoryRequest::new(TextSurfaceHistoryOperation::Undo, delivery);
    assert_eq!(request.operation(), TextSurfaceHistoryOperation::Undo);
    assert_eq!(request.delivery(), delivery);
    assert_eq!(delivery.frame(), 41);
    assert_eq!(delivery.event_index(), 3);
}

#[derive(Default)]
struct OrderedProposalPort(Vec<u64>);

impl TabStripProposalPort for OrderedProposalPort {
    fn accepts_proposal_batches(&self) -> bool {
        true
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        self.0.push(proposal.nonce());
        if proposal.nonce() == REJECTED_NONCE {
            Err(TabStripProposalPortError::Rejected)
        } else {
            Ok(())
        }
    }
}

fn proposal(nonce: u64) -> TabStripProposal {
    TabStripProposal::new(
        nonce,
        TabStripCorrelation::from_opaque_bytes(b"batch-correlation".to_vec()),
        TabStripProposalOperation::SelectNext,
    )
}

#[test]
fn default_proposal_batch_preserves_order_and_stops_at_rejection() {
    let mut port = OrderedProposalPort::default();
    assert!(port.accepts_proposal_batches());
    let batch = TabStripProposalBatch::new(vec![proposal(11), proposal(12), proposal(13)]);
    assert_eq!(batch.len(), 3);
    assert!(!batch.is_empty());
    assert_eq!(
        port.forward_proposal_batch(batch),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_eq!(port.0, vec![11, 12]);
    let empty = TabStripProposalBatch::new(Vec::new());
    assert!(empty.is_empty());
    assert_eq!(port.forward_proposal_batch(empty), Ok(()));
    assert_eq!(port.0, vec![11, 12]);
    assert_eq!(
        TabStripProposalBatch::new(vec![proposal(14)]).into_proposals()[0].nonce(),
        14
    );
}

#[test]
fn navigation_empty_label_reports_raster_error_without_paint_operations() {
    let context = egui::Context::default();
    let mut painter = super::navigation_paint::NavigationPainter::new();
    let mut plan = crate::egui::text_surface::TextSurfacePaintPlan {
        surface_bounds: crate::render_model::UiRect::new(0, 0, 0, 0),
        viewport_bounds: crate::render_model::UiRect::new(0, 0, 0, 0),
        operations: Vec::new(),
    };
    let style = super::types::TextCommandSurfaceStyle::standard().expect("standard style");
    let mut error = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            error = painter
                .label(ui, &mut plan, ui.max_rect(), "", &style)
                .err();
        });
    });
    output.textures_delta.clear();
    assert!(error.is_some_and(|message| !message.is_empty()));
    assert!(plan.operations.is_empty());
}
