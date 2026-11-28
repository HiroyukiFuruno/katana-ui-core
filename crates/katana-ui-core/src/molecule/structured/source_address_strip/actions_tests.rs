use super::apply;
use crate::molecule::structured::{
    SourceAddressAction, SourceAddressEvent, SourceAddressPresentation, SourceAddressStrip,
    SourceAddressSubmissionPolicy,
};

fn strip() -> SourceAddressStrip {
    SourceAddressStrip::new(SourceAddressPresentation::new(
        "Source address",
        "Open source address",
        "Source address input",
    ))
}

#[test]
fn close_history_when_not_open_returns_none() {
    let mut strip = strip();
    assert!(apply(&mut strip, SourceAddressAction::CloseHistory).is_none());
}

#[test]
fn close_candidates_when_not_open_returns_none() {
    let mut strip = strip();
    assert!(apply(&mut strip, SourceAddressAction::CloseCandidates).is_none());
}

#[test]
fn focused_action_is_ignored_when_disabled() {
    let mut strip = strip();
    assert!(matches!(
        apply(&mut strip, SourceAddressAction::SetEnabled(false)),
        Some(SourceAddressEvent::EnabledChanged)
    ));
    assert!(apply(&mut strip, SourceAddressAction::SetFocused(true)).is_none());
}

#[test]
fn require_nonblank_submission_rejects_empty_and_whitespace_drafts() {
    let mut strip = strip().submission_policy(SourceAddressSubmissionPolicy::RequireNonBlank);

    for draft in ["", " \t\n", "\u{2003}"] {
        let _ = apply(&mut strip, SourceAddressAction::SetDraft(draft.to_owned()));
        assert!(apply(&mut strip, SourceAddressAction::Submit).is_none());
    }
}

#[test]
fn require_nonblank_submission_preserves_the_original_nonblank_draft() {
    let mut strip = strip().submission_policy(SourceAddressSubmissionPolicy::RequireNonBlank);
    let draft = "  https://example.invalid/日本語⭐️  ";
    assert!(apply(&mut strip, SourceAddressAction::SetDraft(draft.to_owned())).is_some());

    let event = apply(&mut strip, SourceAddressAction::Submit);
    assert!(matches!(&event, Some(SourceAddressEvent::Submitted(_))));
    let Some(SourceAddressEvent::Submitted(submission)) = event else {
        return;
    };
    assert_eq!(submission.into_draft(), draft);
}
