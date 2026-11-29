use super::*;
use crate::egui::text_command_surface::tab_strip_retained::{
    TabStripDropCandidate, TabStripGroupDragState,
};

const STRIP_WIDTH: f32 = 120.0;
const STRIP_HEIGHT: f32 = 24.0;

#[test]
fn releasing_group_drag_past_all_candidates_proposes_end_of_strip() {
    let (mut state, source, proposals, strip, end_pointer) = end_of_strip_fixture();
    assert!(matches!(
        state.resolve_group_drop(end_pointer, &source, strip),
        Some(drop) if matches!(drop.destination, TabStripGroupPlacement::EndOfStrip)
    ));
    state.group_drag = Some(TabStripGroupDragState {
        source,
        label: TabStripText::new("Source"),
        pointer: end_pointer,
    });

    release_group_drag(&mut state, strip, end_pointer);
    assert_eq!(*proposals.borrow(), 1);
    assert!(state.group_drag.is_none());
}

fn end_of_strip_fixture() -> (
    TabStripRetainedState,
    TabStripGroupTarget,
    std::rc::Rc<RefCell<usize>>,
    egui::Rect,
    egui::Pos2,
) {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source-end");
    let target = TabStripGroupTarget::from_opaque_bytes(b"target-end");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(TabStripGroupDescriptor::new(
            source.copy_for_route(),
            TabStripText::new("Source"),
        ))
        .group(TabStripGroupDescriptor::new(
            target.copy_for_route(),
            TabStripText::new("Target"),
        ));
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("retained state");
    let proposals = std::rc::Rc::new(RefCell::new(0));
    state.port = Some(TabStripProposalPortHandle::new(RecordingPort {
        proposals: std::rc::Rc::clone(&proposals),
    }));
    state.group_drag_candidates = vec![TabStripDropCandidate {
        bounds: egui::Rect::from_min_max(egui::pos2(20.0, 0.0), egui::pos2(60.0, 20.0)),
        kind: TabStripDropCandidateKind::Group(target),
    }];
    (
        state,
        source,
        proposals,
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(STRIP_WIDTH, STRIP_HEIGHT)),
        egui::pos2(100.0, STRIP_HEIGHT / 2.0),
    )
}

fn release_group_drag(state: &mut TabStripRetainedState, strip: egui::Rect, pointer: egui::Pos2) {
    let context = egui::Context::default();
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            state
                .resolve_group_drag(ui, strip, &mut Vec::new())
                .expect("end-of-strip release should forward a proposal");
        },
    );
    output.textures_delta.clear();
}
