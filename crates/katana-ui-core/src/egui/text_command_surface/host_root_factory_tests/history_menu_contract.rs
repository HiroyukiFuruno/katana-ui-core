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

#[path = "history_menu_contract/context_menu_body.rs"]
mod context_menu_body;
use context_menu_body::{
    assert_body, format_from_context_menu, history_click, initial_root, lease,
};
