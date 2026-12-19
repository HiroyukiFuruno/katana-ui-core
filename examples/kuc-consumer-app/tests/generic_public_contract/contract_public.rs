use super::*;

#[test]
fn public_overlay_and_context_menu_emit_lifecycle_event_contract() {
    let mut overlay = ModalOverlay::new("Confirm")
        .open(true)
        .focus_return("editor")
        .dismiss_policy("escape")
        .escape_dismiss(true)
        .outside_click_dismiss(true);
    let dismissed = overlay.apply_action(&UiAction::modal_escape(overlay.state_id().clone()));

    assert!(dismissed.handled);
    assert!(!dismissed.after.open);
    assert_eq!("modal_escape", dismissed.callback_log[0].action);
    assert_eq!("focus_return=editor", dismissed.after.value);

    let mut menu = ContextMenu::new("Actions")
        .item(ContextMenuItem::action("close", "Close"))
        .item(ContextMenuItem::action("copy", "Copy path"));
    menu.apply_context_action(&ContextMenuAction::Open {
        anchor: ContextMenuAnchor::NodeId("toolbar.more".to_string()),
    });
    menu.apply_context_action(&ContextMenuAction::Highlight { path: vec![1] });
    let selected = menu.apply_context_action(&ContextMenuAction::Activate { path: vec![1] });
    let event_names = menu
        .callback_log()
        .iter()
        .map(ContextMenuEvent::name)
        .collect::<Vec<_>>();

    assert_eq!(
        ContextMenuEvent::ItemSelected {
            path: vec![1],
            command: "copy".to_string(),
        },
        selected
    );
    assert_eq!(
        vec![
            "context_menu_opened",
            "context_menu_item_highlighted",
            "context_menu_item_selected",
            "context_menu_closed",
        ],
        event_names
    );
}

#[test]
fn public_source_address_contract_respects_focus_scope_and_submission() {
    let mut strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "Source",
        "Source history",
        "Source access",
    ));
    assert_eq!("Source", strip.presentation().visible());

    strip.set_history(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("history://primary", "history tooltip", "history access"),
        b"h1".to_vec(),
    )]);
    strip.set_candidates(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("candidate://next", "candidate tooltip", "candidate access"),
        b"c1".to_vec(),
    )]);

    assert!(matches!(
        strip.apply_action(SourceAddressAction::OpenCandidates),
        Some(SourceAddressEvent::CandidatesOpened)
    ));
    assert!(strip.candidates_open());
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetFocused(true)),
        Some(SourceAddressEvent::Focused)
    ));
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SelectCandidate(0)),
        Some(SourceAddressEvent::CandidateSelected)
    ));
    assert_eq!(strip.draft(), "candidate://next");
    assert_eq!(strip.selected_candidate(), Some(0));
    assert!(strip.apply_action(SourceAddressAction::Submit).is_some());

    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetEnabled(false)),
        Some(SourceAddressEvent::EnabledChanged)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::SetFocused(true))
            .is_none()
    );
    assert!(strip.apply_action(SourceAddressAction::Submit).is_none());
}
