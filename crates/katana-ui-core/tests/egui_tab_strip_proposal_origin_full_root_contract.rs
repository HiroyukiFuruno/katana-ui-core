#![cfg(feature = "egui")]

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripProjectionLease,
    TabStripProposal, TabStripProposalOperation, TabStripProposalOrigin, TabStripProposalPort,
    TabStripProposalPortError, TabStripSurfaceCapabilities, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

type OriginRecord = (
    TabStripCorrelation,
    TabStripProposalOperation,
    Option<TabStripProposalOrigin>,
);

type OriginRecords = Arc<Mutex<Vec<OriginRecord>>>;

#[derive(Clone, Default)]
struct RecordingPort(OriginRecords);

#[test]
fn public_full_root_keeps_drag_terminal_on_start_lease_and_forwards_it_once() {
    let old = Arc::new(Mutex::new(Vec::new()));
    let new = Arc::new(Mutex::new(Vec::new()));
    let mut root = mounted(1, Arc::clone(&old));
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let source = bounds(&initial, "Body");
    let target = bounds(&initial, "Target");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source.center()),
            egui::Event::PointerButton {
                pos: source.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(target.center())],
    );
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(2))
                .with_proposal_port(RecordingPort(new.clone())),
        ),
    )
    .unwrap();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(target.center()),
            egui::Event::PointerButton {
                pos: target.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let old_records = old.lock().unwrap();
    assert!(old_records.iter().any(|(correlation, operation, origin)| {
        correlation == &TabStripCorrelation::from_opaque_bytes(b"origin-correlation-1")
            && matches!(
                operation,
                TabStripProposalOperation::FinishDrag {
                    committed: true,
                    ..
                }
            )
            && *origin == Some(TabStripProposalOrigin::DragTerminal)
    }));
    assert_eq!(
        old_records
            .iter()
            .filter(|(_, operation, _)| matches!(
                operation,
                TabStripProposalOperation::FinishDrag { .. }
            ))
            .count(),
        1
    );
    assert!(new.lock().unwrap().is_empty());
}

#[path = "egui_tab_strip_proposal_origin_full_root_contract/full_public_root.rs"]
mod full_public_root;
use full_public_root::{bounds, click, frame};

#[path = "egui_tab_strip_proposal_origin_full_root_contract/recording_port.rs"]
mod recording_port;
use recording_port::{mounted, projection, token};
