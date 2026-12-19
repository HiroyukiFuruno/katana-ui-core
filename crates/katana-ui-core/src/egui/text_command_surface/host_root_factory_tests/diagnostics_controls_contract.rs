use super::input_actions::{activate, key, node};

use super::navigation_contract::frame;

use super::*;

use crate::egui::text_command_surface::root::{
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use crate::molecule::selection::ContextMenuEvent;

use crate::molecule::{
    BulkFixSkipReason, DiagnosticAction, DiagnosticId, DiagnosticItem, DiagnosticLocation,
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsListEvent, DiagnosticsListOptions,
};

use crate::text_surface::TextSurfaceEvent;

use std::{cell::RefCell, rc::Rc};

struct Dispatch(Rc<RefCell<Vec<DiagnosticsListEvent>>>);

fn diagnostics_token() -> EguiTextCommandSurfacePresentationToken {
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"diagnostics-controls",
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token")
}

#[test]
fn root_diagnostic_groups_keep_closed_rows_out_of_focus_and_stale_accesskit() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let ctx = egui::Context::default();
        let mut root = root();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (old_item, _) = node(&full, "Error: first diagnostic");
        let (collapsed, _) = activate(&ctx, &mut root, &full, "− first (1)", mode);
        assert!(matches!(
            collect(&collapsed).as_slice(),
            [DiagnosticsListEvent::GroupExpansionChanged {
                expanded: false,
                ..
            }]
        ));
        let (_, full) = frame(&ctx, &mut root, vec![]);
        assert!(
            !full
                .platform_output
                .accesskit_update
                .as_ref()
                .expect("AX")
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Error: first diagnostic"))
        );
        let stale = frame(
            &ctx,
            &mut root,
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_node: old_item,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    data: None,
                },
            )],
        )
        .0;
        assert!(collect(&stale).is_empty());
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (all, _) = activate(&ctx, &mut root, &full, "すべて折りたたむ", mode);
        assert_eq!(collect(&all).len(), 1);
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (all, _) = activate(&ctx, &mut root, &full, "すべて展開", mode);
        assert_eq!(collect(&all).len(), 2);
    }
}

#[test]
fn root_diagnostic_activation_navigation_is_distinct_from_arrow_selection() {
    for mode in ["pointer", "accesskit"] {
        let ctx = egui::Context::default();
        let mut root = root();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (active, _) = activate(&ctx, &mut root, &full, "Error: first diagnostic", mode);
        assert_eq!(
            collect(&active),
            vec![
                DiagnosticsListEvent::DiagnosticSelected {
                    id: DiagnosticId::new("a")
                },
                DiagnosticsListEvent::NavigateRequested {
                    id: DiagnosticId::new("a")
                }
            ]
        );
        assert_eq!(
            collect(&frame(&ctx, &mut root, vec![key(egui::Key::Enter)]).0),
            vec![DiagnosticsListEvent::NavigateRequested {
                id: DiagnosticId::new("a")
            }]
        );
        assert_eq!(
            collect(&frame(&ctx, &mut root, vec![key(egui::Key::ArrowDown)]).0),
            vec![DiagnosticsListEvent::DiagnosticSelected {
                id: DiagnosticId::new("b")
            }]
        );
    }
}

#[test]
fn root_diagnostic_accesskit_row_activation_ignores_previous_quickfix_pointer_position() {
    let ctx = egui::Context::default();
    let mut root = root();
    let (_, full) = frame(&ctx, &mut root, vec![]);
    let (fixed, full) = activate(&ctx, &mut root, &full, "fix a", "pointer");
    assert_eq!(
        collect(&fixed),
        vec![DiagnosticsListEvent::DiagnosticFixApplied {
            id: DiagnosticId::new("a")
        }]
    );
    let (activated, _) = activate(
        &ctx,
        &mut root,
        &full,
        "Error: first diagnostic",
        "accesskit",
    );
    assert_eq!(
        collect(&activated),
        vec![
            DiagnosticsListEvent::DiagnosticSelected {
                id: DiagnosticId::new("a")
            },
            DiagnosticsListEvent::NavigateRequested {
                id: DiagnosticId::new("a")
            }
        ]
    );
}

#[path = "diagnostics_controls_contract/root_dispatch_diagnostic.rs"]
mod root_dispatch_diagnostic;
use root_dispatch_diagnostic::{collect, root};
