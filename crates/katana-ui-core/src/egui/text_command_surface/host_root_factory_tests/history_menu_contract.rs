use super::history_menu_support::HistoryCommands;
use super::input_actions::{activate, node};
use super::navigation_contract::frame;
use super::*;
use crate::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};
use crate::egui::text_command_surface::{KucUiSelectionAvailability, KucUiSelectionRestoreError};
use crate::molecule::command_chrome::{CommandChromeAction, CommandChromeToolbarPresentation};
use crate::text_surface::{TextSurfaceFocusRequest, TextSurfaceFocusRequestToken};

const ORIGINAL: &str = "日本語 ⭐️ alpha";
const FORMATTED: &str = "# 日本語 ⭐️ alpha";
const DOCUMENT: &str = "History menu document";

fn lease(
    revision: u64,
    body: &str,
    initial: bool,
    readonly: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let mut value = presentation();
    value.text.value = body.to_owned();
    value.text.accessibility_label = DOCUMENT.to_owned();
    value.text.selection_start = body.len();
    value.text.selection_end = 0;
    value.text.readonly = readonly;
    value.text.focus_request = initial.then(|| {
        TextSurfaceFocusRequest::new(
            TextSurfaceFocusRequestToken::new("history-menu-initial-focus"),
            true,
        )
    });
    value.toolbar = Some(CommandChromeToolbarPresentation {
        actions: vec![
            CommandChromeAction::new("undo", "Undo ⭐️"),
            CommandChromeAction::new("redo", "Redo ⭐️"),
        ],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    });
    value.context_menu = Some(ContextMenuPresentation {
        visible: true,
        items: vec![ContextMenuPresentationItem::action("format", "Format ⭐️")],
    });
    EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            revision,
            b"history-menu-root",
            value,
            TextCommandSurfaceStyle::standard().expect("style"),
        )
        .expect("token"),
        |_| Ok(None),
    )
}

fn initial_root() -> (
    egui::Context,
    EguiTextCommandSurfaceHostRoot,
    KucUiSelectionSnapshot,
    egui::FullOutput,
) {
    let ctx = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, ORIGINAL, true, false))
        .expect("root");
    frame(&ctx, &mut root, vec![]);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    let saved = root
        .ui_selection_before_input()
        .snapshot()
        .expect("focused original selection")
        .clone();
    (ctx, root, saved, full)
}

fn format_from_context_menu(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    commands: &mut HistoryCommands,
) -> (KucUiSelectionSnapshot, egui::FullOutput) {
    let (document, _) = node(full, DOCUMENT);
    let (_, menu) = frame(
        ctx,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ShowContextMenu,
                target_node: document,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    );
    let (formatted, _) = activate(ctx, root, &menu, "Format ⭐️", "pointer");
    formatted
        .forward_events_once(commands)
        .expect("forward format once");
    assert!(formatted.forward_events_once(commands).is_err());
    assert_eq!(commands.0, ["format"]);
    root.synchronize_with_lease(lease(2, FORMATTED, false, false))
        .expect("host format projection");
    let (_, full) = frame(ctx, root, vec![]);
    assert_body(&full, FORMATTED);
    let selected = root
        .ui_selection_before_input()
        .snapshot()
        .expect("formatted UI selection")
        .clone();
    (selected, full)
}

fn history_click(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
    commands: &mut HistoryCommands,
) -> egui::FullOutput {
    let (clicked, full) = activate(ctx, root, full, label, "pointer");
    clicked
        .forward_events_once(commands)
        .expect("forward history command");
    assert!(clicked.forward_events_once(commands).is_err());
    full
}

fn restore_host_transaction(
    root: &mut EguiTextCommandSurfaceHostRoot,
    revision: u64,
    body: &str,
    saved: &KucUiSelectionSnapshot,
) {
    root.synchronize_with_lease(lease(revision, body, false, false))
        .expect("restore host body");
    let request = saved.restore_request();
    root.restore_ui_selection_once(&request)
        .expect("restore opaque UI without a body click");
    assert_eq!(
        root.restore_ui_selection_once(&request),
        Err(KucUiSelectionRestoreError::DuplicateRequest)
    );
    assert_eq!(
        root.ui_selection_before_input().availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(saved));
}

#[test]
fn context_menu_then_toolbar_undo_redo_restores_body_and_opaque_selection_without_extra_clicks() {
    let (ctx, mut root, original, full) = initial_root();
    let mut commands = HistoryCommands::default();
    let (formatted, full) = format_from_context_menu(&ctx, &mut root, &full, &mut commands);
    history_click(&ctx, &mut root, &full, "Undo ⭐️", &mut commands);
    assert_eq!(commands.0, ["format", "undo"]);
    restore_host_transaction(&mut root, 3, ORIGINAL, &original);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    assert_body(&full, ORIGINAL);
    history_click(&ctx, &mut root, &full, "Redo ⭐️", &mut commands);
    assert_eq!(commands.0, ["format", "undo", "redo"]);
    restore_host_transaction(&mut root, 4, FORMATTED, &formatted);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    assert_body(&full, FORMATTED);
    assert_eq!(commands.0, ["format", "undo", "redo"]);
}

#[test]
fn failed_history_restore_rolls_back_body_and_selection_before_committing_host_history() {
    let (ctx, mut root, original, full) = initial_root();
    let mut commands = HistoryCommands::default();
    let (formatted, full) = format_from_context_menu(&ctx, &mut root, &full, &mut commands);
    history_click(&ctx, &mut root, &full, "Undo ⭐️", &mut commands);
    let mut applied_history = Vec::new();
    root.synchronize_with_lease(lease(3, ORIGINAL, false, true))
        .expect("candidate protected body");
    let request = original.restore_request();
    let result = root.restore_ui_selection_once(&request);
    assert_eq!(
        result,
        Err(KucUiSelectionRestoreError::Unavailable(
            KucUiSelectionAvailability::Readonly
        ))
    );
    if result.is_ok() {
        applied_history.push("undo");
    }
    restore_host_transaction(&mut root, 4, FORMATTED, &formatted);
    let (_, full) = frame(&ctx, &mut root, vec![]);
    assert_body(&full, FORMATTED);
    assert!(applied_history.is_empty());
    assert_eq!(commands.0, ["format", "undo"]);
    assert_eq!(
        root.ui_selection_before_input().snapshot(),
        Some(&formatted)
    );
}

fn assert_body(full: &egui::FullOutput, expected: &str) {
    let tree = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("public AX tree");
    assert!(
        tree.nodes
            .iter()
            .any(|(_, node)| node.label() == Some(DOCUMENT) && node.value() == Some(expected))
    );
}
