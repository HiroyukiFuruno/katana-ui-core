use super::*;
use crate::egui::text_command_surface::tab_strip_proposal_port::{
    TabStripProposal, TabStripProposalOperation, TabStripProposalPort, TabStripProposalPortError,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
use crate::molecule::selection::ContextMenuEvent;
use crate::text_surface::TextSurfaceEvent;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[path = "preserving_state_drag/preserving_state_drag_setup.rs"]
mod preserving_state_drag_setup;
use preserving_state_drag_setup::{lease, preserving_drag_scenario};

struct NoopDispatcher;

impl KucRootEventBatchDispatcher for NoopDispatcher {
    type Error = ();

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_toolbar_events(&mut self, _: Vec<CommandChromeToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_floating_events(&mut self, _: Vec<FloatingCommandToolbarEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(&mut self, _: Vec<CommandChromeSearchEvent>) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(&mut self, _: Vec<ContextMenuEvent>) -> Result<(), ()> {
        Ok(())
    }
}

struct NoopForwarder;

impl KucRootEventBatchForwarder for NoopForwarder {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport
            .dispatch_once(&mut NoopDispatcher)
            .map(|_| ())
            .map_err(|_| ())
    }
}

struct RecordingPort {
    operations: Rc<RefCell<Vec<&'static str>>>,
    reject_cancel: Rc<Cell<bool>>,
}

const TEST_SCREEN_WIDTH: f32 = 800.0;
const TEST_SCREEN_HEIGHT: f32 = 600.0;

impl TabStripProposalPort for RecordingPort {
    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        match proposal.into_operation() {
            TabStripProposalOperation::CancelDrag if self.reject_cancel.get() => {
                Err(TabStripProposalPortError::Rejected)
            }
            TabStripProposalOperation::CancelDrag => {
                self.operations.borrow_mut().push("cancel");
                Ok(())
            }
            TabStripProposalOperation::StartDrag(_) => {
                self.operations.borrow_mut().push("start");
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

fn tab_projection(
    revision: u64,
    target: &TabStripTabTarget,
    draggable: bool,
) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(format!("drag-correlation-{revision}")),
    )
    .tab(
        TabStripTabDescriptor::new(target.clone(), TabStripText::new("drag source")).capabilities(
            TabStripTabCapabilities::new()
                .selectable(true)
                .draggable(draggable),
        ),
    )
}

fn render_root(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    input: egui::RawInput,
) -> EguiTextCommandSurfaceHostRootFrame {
    let mut frame = None;
    let mut output = context.run_ui(input, |ui| {
        frame = Some(root.show(ui));
    });
    output.textures_delta.clear();
    frame.expect("root frame").expect("root render")
}

fn source_center(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot) -> egui::Pos2 {
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TEST_SCREEN_WIDTH, TEST_SCREEN_HEIGHT),
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            frame = Some(root.show(ui));
        },
    );
    let bounds = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(_, node)| (node.label() == Some("drag source")).then(|| node.bounds()))
        })
        .flatten()
        .expect("drag source accessibility bounds");
    output.textures_delta.clear();
    frame.expect("root frame").expect("root render");
    egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    )
}

#[test]
fn preserving_state_preflights_tab_cancel_before_replacing_router_or_body() {
    let mut scenario = preserving_drag_scenario();
    let body_before = presentation().text.value;
    let new_operations = Rc::new(RefCell::new(Vec::new()));
    let invalid = lease(
        2,
        &scenario.target,
        false,
        Some("stale new body"),
        scenario.style.clone(),
        Rc::clone(&scenario.active_router),
        "new",
        Rc::clone(&new_operations),
        Rc::new(Cell::new(false)),
    );
    preserving_state_drag_setup::assert_rejected_sync_preserves_old_root(
        &mut scenario.root,
        invalid,
        &body_before,
        &scenario.old_operations,
        &new_operations,
        &scenario.context,
        &scenario.active_router,
    );

    scenario.reject_cancel.set(false);
    let retry = lease(
        2,
        &scenario.target,
        false,
        Some("stale new body"),
        scenario.style,
        Rc::clone(&scenario.active_router),
        "retry",
        Rc::new(RefCell::new(Vec::new())),
        Rc::new(Cell::new(false)),
    );
    preserving_state_drag_setup::assert_retry_replaces_root(
        &mut scenario.root,
        retry,
        &body_before,
        &scenario.old_operations,
        &scenario.context,
        &scenario.active_router,
    );
}
