use super::*;

#[test]
fn public_source_address_contract_covers_open_close_reenable_and_opaque_debug() {
    let presentation = SourceAddressPresentation::new(
        String::from("visible"),
        String::from("tooltip"),
        String::from("accessible"),
    );
    assert_eq!(presentation.visible(), "visible");
    assert_eq!(presentation.tooltip(), "tooltip");
    assert_eq!(presentation.accessibility(), "accessible");

    let history = SourceAddressEntry::new(
        SourceAddressPresentation::new("history", "history tip", "history access"),
        b"secret-history".to_vec(),
    );
    assert_eq!(history.presentation().visible(), "history");
    assert_eq!(format!("{history:?}"), "SourceAddressEntry(..)");
    let candidate = SourceAddressEntry::new(
        SourceAddressPresentation::new("candidate", "candidate tip", "candidate access"),
        b"secret-candidate".to_vec(),
    );

    let mut strip = SourceAddressStrip::new(presentation);
    strip.set_history(vec![history]);
    strip.set_candidates(vec![candidate]);
    assert_eq!(strip.history().len(), 1);
    assert_eq!(strip.candidates().len(), 1);
    assert!(strip.presentation().visible().contains("visible"));

    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetDraft("draft".into())),
        Some(SourceAddressEvent::DraftChanged)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::SetDraft("draft".into()))
            .is_none()
    );
    assert!(matches!(
        strip.apply_action(SourceAddressAction::OpenHistory),
        Some(SourceAddressEvent::HistoryOpened)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::OpenHistory)
            .is_none()
    );
    assert!(matches!(
        strip.apply_action(SourceAddressAction::CloseHistory),
        Some(SourceAddressEvent::HistoryClosed)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::CloseHistory)
            .is_none()
    );
    assert!(
        strip
            .apply_action(SourceAddressAction::SelectHistory(9))
            .is_none()
    );
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SelectHistory(0)),
        Some(SourceAddressEvent::HistorySelected)
    ));
    assert_eq!(strip.selected_history(), Some(0));

    assert!(matches!(
        strip.apply_action(SourceAddressAction::OpenCandidates),
        Some(SourceAddressEvent::CandidatesOpened)
    ));
    assert!(matches!(
        strip.apply_action(SourceAddressAction::CloseCandidates),
        Some(SourceAddressEvent::CandidatesClosed)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::SelectCandidate(9))
            .is_none()
    );
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SelectCandidate(0)),
        Some(SourceAddressEvent::CandidateSelected)
    ));
    assert_eq!(strip.selected_candidate(), Some(0));

    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetFocused(true)),
        Some(SourceAddressEvent::Focused)
    ));
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetFocused(false)),
        Some(SourceAddressEvent::Blurred)
    ));
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetEnabled(false)),
        Some(SourceAddressEvent::EnabledChanged)
    ));
    assert!(
        strip
            .apply_action(SourceAddressAction::SetFocused(true))
            .is_none()
    );
    assert!(matches!(
        strip.apply_action(SourceAddressAction::SetEnabled(true)),
        Some(SourceAddressEvent::EnabledChanged)
    ));
    assert!(strip.enabled());

    let submitted_draft = match strip.apply_action(SourceAddressAction::Submit) {
        Some(SourceAddressEvent::Submitted(submission)) => Some(submission.into_draft()),
        _ => None,
    };
    assert_eq!(submitted_draft.as_deref(), Some("candidate"));
    let debug = format!("{strip:?}");
    assert!(!debug.contains("secret-history"));
    assert!(!debug.contains("secret-candidate"));
}
