use super::*;

#[test]
fn selector_accessors_preserve_identity_and_class() {
    let selector =
        KucInteractionSelector::new("opaque-action", KucInteractionActionClass::FloatingToolbar);
    assert_eq!(selector.action_identity(), "opaque-action");
    assert_eq!(
        selector.action_class(),
        KucInteractionActionClass::FloatingToolbar
    );
}

#[test]
fn locator_error_display_covers_every_variant() {
    let cases = [
        (
            KucInteractionLocatorError::Missing,
            "interaction action is missing",
        ),
        (
            KucInteractionLocatorError::Disabled,
            "interaction action is disabled",
        ),
        (
            KucInteractionLocatorError::Hidden,
            "interaction action is hidden",
        ),
        (
            KucInteractionLocatorError::Ambiguous,
            "interaction action is ambiguous",
        ),
        (
            KucInteractionLocatorError::Duplicate,
            "interaction action is duplicated",
        ),
    ];
    for (error, expected) in cases {
        let source: &dyn std::error::Error = &error;
        assert_eq!(source.to_string(), expected);
    }
}

#[test]
fn request_error_display_covers_every_variant() {
    let cases = [
        (
            KucInteractionRequestError::RootMismatch,
            "interaction request belongs to another root",
        ),
        (
            KucInteractionRequestError::Stale,
            "interaction request is stale",
        ),
        (
            KucInteractionRequestError::Duplicate,
            "interaction request is duplicated",
        ),
        (
            KucInteractionRequestError::AlreadyQueued,
            "interaction request is already queued",
        ),
    ];
    for (error, expected) in cases {
        let source: &dyn std::error::Error = &error;
        assert_eq!(source.to_string(), expected);
    }
}

#[test]
fn opaque_request_debug_hides_payload() {
    let request = KucOpaqueInteractionRequest {
        root_identity: "secret-root".into(),
        state_revision: 1,
        correlation_fingerprint: "secret-correlation".into(),
        events: vec![egui::Event::Copy],
        queued: false,
    };
    assert_eq!(format!("{request:?}"), "KucOpaqueInteractionRequest(..)");
}
