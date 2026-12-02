use super::super::tab_strip_proposal_port::{
    TabStripInlineRenameStarted, TabStripProposal, TabStripProposalPort, TabStripProposalPortError,
    TabStripProposalPortHandle,
};
use super::*;
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
    TabStripGroupPopupPresentation, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripProposalOperation, TabStripRenamePolicy, TabStripText,
};
use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

const VIEWPORT_WIDTH_PX: f32 = 320.0;
const VIEWPORT_HEIGHT_PX: f32 = 80.0;

struct RecordingPort {
    starts: Rc<RefCell<Vec<TabStripGroupTarget>>>,
    names: Rc<RefCell<Vec<String>>>,
}

impl TabStripProposalPort for RecordingPort {
    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        self.starts.borrow_mut().push(receipt.group());
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        if let TabStripProposalOperation::RenameGroup { name, .. } = proposal.into_operation() {
            self.names.borrow_mut().push(name.as_str().to_owned());
        }
        Ok(())
    }
}

fn state_with_projection(projection: TabStripProjection) -> TabStripRetainedState {
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    TabStripRetainedState::from_lease(TabStripProjectionLease::new(projection), catalog, config)
        .expect("retained state must accept the host projection")
}

fn render_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    events: Vec<egui::Event>,
) {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(VIEWPORT_WIDTH_PX, VIEWPORT_HEIGHT_PX),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            state
                .show(ui)
                .expect("inline rename projection must render");
        },
    );
    output.textures_delta.clear();
}

#[test]
fn inline_rename_projection_delivers_one_start_receipt_after_its_visible_frame() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"issue-186-inline-rename");
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"issue-186-inline-rename-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(target.copy_for_route(), TabStripText::new("Rename me"))
            .capabilities(TabStripGroupCapabilities::new().renamable(true))
            .popup(
                TabStripGroupPopupPresentation::new()
                    .request_inline_rename(true)
                    .rename_placeholder(TabStripText::new("New group name")),
            ),
    );
    let mut state = state_with_projection(projection);
    let delivered = Rc::new(RefCell::new(Vec::new()));
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort {
        starts: Rc::clone(&delivered),
        names: Rc::new(RefCell::new(Vec::new())),
    }));
    let context = egui::Context::default();

    for _ in 0..3 {
        render_frame(&context, &mut state, Vec::new());
    }

    assert_eq!(&*delivered.borrow(), &[target]);
}

#[test]
fn inline_rename_text_input_delivers_on_change_proposal_after_visible_frame() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"issue-186-rename-input");
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"issue-186-rename-input-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(target.copy_for_route(), TabStripText::new("Before"))
            .capabilities(TabStripGroupCapabilities::new().renamable(true))
            .popup(
                TabStripGroupPopupPresentation::new()
                    .request_inline_rename(true)
                    .rename_placeholder(TabStripText::new("New group name"))
                    .rename_policy(TabStripRenamePolicy::OnChange),
            ),
    );
    let mut state = state_with_projection(projection);
    let starts = Rc::new(RefCell::new(Vec::new()));
    let names = Rc::new(RefCell::new(Vec::new()));
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort {
        starts: Rc::clone(&starts),
        names: Rc::clone(&names),
    }));
    let context = egui::Context::default();

    for _ in 0..3 {
        render_frame(&context, &mut state, Vec::new());
    }
    render_frame(
        &context,
        &mut state,
        vec![egui::Event::Text("Renamed".to_owned())],
    );
    for _ in 0..2 {
        render_frame(&context, &mut state, Vec::new());
    }

    assert_eq!(&*starts.borrow(), &[target]);
    assert!(names.borrow().iter().any(|name| name.contains("Renamed")));
}
