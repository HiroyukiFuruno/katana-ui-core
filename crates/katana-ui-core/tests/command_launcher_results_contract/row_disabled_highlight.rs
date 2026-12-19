use super::*;

#[test]
fn result_row_preserves_visual_metadata_without_domain_action() {
    let palette = CommandPalette::new("Commands")
        .result_row(primary_row())
        .highlighted_index(Some(0));
    let tree = UiTree::new(palette);
    let root = tree.root();
    let row = &root.children()[0];

    assert_eq!(UiNodeKind::CommandPalette, root.kind());
    assert_eq!(UiNodeKind::CommandResultRow, row.kind());
    assert_eq!("format", row.props().command_result.id);
    assert_eq!("Format Document", row.props().label);
    assert_eq!("Rust Analyzer", row.props().command_result.secondary_label);
    assert_eq!("code", row.props().command_result.icon);
    assert_eq!("editor", row.props().command_result.provider_id);
    assert_eq!("source", row.props().command_result.group_id);
    assert!(!row.props().disabled);
    assert!(
        row.children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::ShortcutCombo)
    );
}

#[test]
fn query_change_updates_state_and_highlights_first_enabled_row() {
    let mut palette = CommandPalette::new("Commands")
        .result_row(disabled_row())
        .result_row(primary_row());
    let events = palette.apply_launcher_action(CommandLauncherAction::SetQuery("theme".into()));

    assert_eq!("theme", palette.query_model());
    assert_eq!(Some(1), palette.command_highlighted_index_model());
    assert_eq!(
        events,
        vec![
            CommandLauncherEvent::QueryChanged("theme".to_string()),
            CommandLauncherEvent::ResultHighlighted {
                index: Some(1),
                id: Some("format".to_string())
            }
        ]
    );
}

#[test]
fn keyboard_moves_highlight_and_disabled_row_does_not_execute() {
    let mut palette = CommandPalette::new("Commands")
        .result_row(primary_row())
        .result_row(disabled_row())
        .result_row(CommandResultRow::new("open", "Open File"))
        .highlighted_index(Some(0));

    assert_eq!(
        vec![CommandLauncherEvent::ResultHighlighted {
            index: Some(1),
            id: Some("locked".to_string())
        }],
        palette.apply_launcher_action(CommandLauncherAction::Keyboard(
            CommandKeyboardInput::ArrowDown
        ))
    );
    assert!(
        palette
            .apply_launcher_action(CommandLauncherAction::Keyboard(CommandKeyboardInput::Enter))
            .is_empty()
    );

    assert_eq!(
        vec![CommandLauncherEvent::ResultHighlighted {
            index: Some(2),
            id: Some("open".to_string())
        }],
        palette.apply_launcher_action(CommandLauncherAction::MoveHighlight(HighlightMove::Last))
    );
    assert_eq!(
        vec![CommandLauncherEvent::ResultExecuted {
            id: "open".to_string()
        }],
        palette.apply_launcher_action(CommandLauncherAction::SelectHighlighted)
    );
}

#[test]
fn keyboard_escape_closes_command_palette() {
    let mut palette = CommandPalette::new("Commands").result_row(primary_row());

    assert_eq!(
        vec![CommandLauncherEvent::Closed],
        palette.apply_launcher_action(CommandLauncherAction::Keyboard(
            CommandKeyboardInput::Escape
        ))
    );
}

#[test]
fn virtualization_keeps_an_already_visible_highlight_and_renders_disabled_reason() {
    let palette = CommandPalette::new("Commands")
        .result_row(disabled_row())
        .highlighted_index(Some(0))
        .virtualization(VirtualizationConfig {
            enabled: true,
            total_count: 1,
            viewport_offset: 0,
            viewport_height: 30,
            overscan: 0,
            row_height_provider: RowHeightProvider::Fixed { height: 10 },
            keep_focused_in_window: true,
            focused_index: Some(0),
        });
    let tree = UiTree::new(palette);
    let row = &tree.root().children()[0];

    assert_eq!(
        "Locked command disabled: Workspace is readonly",
        row.props().accessibility_label
    );
    assert!(
        row.children()
            .iter()
            .any(|child| child.props().label == "Workspace is readonly")
    );
}

pub(super) fn primary_row() -> CommandResultRow {
    CommandResultRow::new("format", "Format Document")
        .secondary_label("Rust Analyzer")
        .icon("code")
        .provider_id("editor")
        .group_id("source")
        .shortcut(ShortcutCombo::new(
            "Format",
            KeyCombo::new(
                KeyModifiers::command_shift(),
                KeyKind::Named(NamedKey::Enter),
            ),
        ))
}

pub(super) fn disabled_row() -> CommandResultRow {
    CommandResultRow::new("locked", "Locked command").disabled("Workspace is readonly")
}
