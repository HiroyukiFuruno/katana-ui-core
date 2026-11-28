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
impl KucRootEventBatchDispatcher for Dispatch {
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
    fn dispatch_diagnostics_list_events(
        &mut self,
        events: Vec<DiagnosticsListEvent>,
    ) -> Result<(), ()> {
        self.0.borrow_mut().extend(events);
        Ok(())
    }
}
impl KucRootEventBatchForwarder for Dispatch {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}
fn diagnostics_list() -> DiagnosticsList {
    DiagnosticsList::new("diagnostics")
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Source,
            navigate_on_activation: true,
            ..Default::default()
        })
        .scope("all", "all", "all scope")
        .scope("one", "one", "one scope")
        .item(
            DiagnosticItem::new(
                "a",
                DiagnosticSeverity::Error,
                "first diagnostic",
                DiagnosticLocation::new("opaque-a", 1, 1),
            )
            .source("first")
            .scopes(["all", "one"])
            .quickfix(DiagnosticAction::new("fix-a", "fix a"))
            .supplemental_action(DiagnosticAction::new("details-a", "詳細")),
        )
        .item(
            DiagnosticItem::new(
                "b",
                DiagnosticSeverity::Warning,
                "second diagnostic",
                DiagnosticLocation::new("opaque-b", 1, 1),
            )
            .source("second")
            .scope("all"),
        )
        .item(
            DiagnosticItem::new(
                "c",
                DiagnosticSeverity::Hint,
                "outside diagnostic",
                DiagnosticLocation::new("opaque-c", 1, 1),
            )
            .source("outside")
            .scope("outside"),
        )
}

fn diagnostics_token() -> EguiTextCommandSurfacePresentationToken {
    EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"diagnostics-controls",
        presentation(),
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token")
}

fn root() -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            EguiTextCommandSurfaceHostProjectionLease::new(diagnostics_token(), |_| Ok(None))
                .with_status_diagnostics(
                    StatusDiagnosticsProjectionLease::new()
                        .with_diagnostics_list(diagnostics_list()),
                ),
        )
        .expect("root")
}
fn collect(record: &EguiTextCommandSurfaceHostRootFrame) -> Vec<DiagnosticsListEvent> {
    let events = Rc::new(RefCell::new(Vec::new()));
    record
        .forward_events_once(&mut Dispatch(events.clone()))
        .expect("delivery");
    events.borrow().clone()
}

#[test]
fn root_diagnostic_supplemental_action_has_distinct_once_event_for_all_input_modes() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let ctx = egui::Context::default();
        let mut root = root();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (record, _) = activate(&ctx, &mut root, &full, "詳細", mode);
        assert_eq!(
            collect(&record),
            vec![DiagnosticsListEvent::SupplementalActionRequested {
                id: DiagnosticId::new("a"),
                action_id: "details-a".into()
            }],
            "{mode}"
        );
        assert!(
            record
                .forward_events_once(&mut Dispatch(Rc::new(RefCell::new(Vec::new()))))
                .is_err()
        );
        assert!(collect(&frame(&ctx, &mut root, vec![]).0).is_empty());
    }
}
#[test]
fn root_diagnostic_bulk_ui_separates_applied_skipped_and_cancel() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let ctx = egui::Context::default();
        let mut root = root();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (opened, _) = activate(&ctx, &mut root, &full, "一括修正のプレビュー", mode);
        assert_eq!(
            collect(&opened),
            vec![DiagnosticsListEvent::BulkFixPreviewOpened]
        );
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (confirmed, _) = activate(&ctx, &mut root, &full, "適用", mode);
        assert_eq!(
            collect(&confirmed),
            vec![DiagnosticsListEvent::BulkFixApplied {
                applied_ids: vec![DiagnosticId::new("a")],
                skipped_ids: vec![
                    (DiagnosticId::new("b"), BulkFixSkipReason::NoQuickfix),
                    (DiagnosticId::new("c"), BulkFixSkipReason::FilteredOut)
                ]
            }]
        );
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let _ = activate(&ctx, &mut root, &full, "一括修正のプレビュー", mode);
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (cancelled, _) = activate(&ctx, &mut root, &full, "キャンセル", mode);
        assert_eq!(
            collect(&cancelled),
            vec![DiagnosticsListEvent::BulkFixPreviewCancelled]
        );
    }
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
