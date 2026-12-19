use super::{SanitizedDocumentRootIdentity, SanitizedDocumentRootInput};

use crate::egui::text_command_surface::sanitized_document_root::{
    SanitizedCommandGroup, SanitizedCommandItem, SanitizedCommandProjection,
    SanitizedCommandTarget, SanitizedContextMenuItem, SanitizedContextMenuProjectionBuilder,
    SanitizedContextMenuTarget, SanitizedDocumentRootStyleKey, SanitizedSearchControlPresentation,
    SanitizedSearchLocalizedPresentation, SanitizedSearchOperationPresentation,
    SanitizedSearchProjectionBuilder, SanitizedSearchResultSummaryPresentation,
    SanitizedSearchTarget, SanitizedSearchTextPresentation, SanitizedSearchUnavailablePresentation,
    SanitizedTab, SanitizedTabGroup, SanitizedTabProjection, SanitizedTabTarget,
};

#[test]
fn identity_comparison_and_fingerprint_are_stable() {
    let first = SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 3]);
    let same = SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 3]);
    let different = SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 4]);

    assert!(first.same_identity(&same));
    assert!(!first.same_identity(&different));
    assert_eq!(first.stable_fingerprint(), first.stable_fingerprint());
    assert_ne!(first.stable_fingerprint(), different.stable_fingerprint());
    assert_eq!(first.stable_fingerprint().len(), 64);
}

#[test]
fn floating_command_projection_is_optional_and_compared_separately() {
    let base = |projection| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_floating_command_projection(projection)
    };

    let first_projection = command_projection(1);
    let same_projection = command_projection(1);
    let different_projection = command_projection(2);

    assert_eq!(
        first_projection.stable_fingerprint(),
        same_projection.stable_fingerprint()
    );
    assert_ne!(
        first_projection.stable_fingerprint(),
        different_projection.stable_fingerprint()
    );
    assert!(base(first_projection).same_command_projection_as(&base(same_projection)));
    assert!(!base(command_projection(1)).same_command_projection_as(&base(different_projection)));
    assert!(!base(command_projection(1)).same_command_projection_as(
        &SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
    ));
}

#[test]
fn tab_projection_comparison_is_equal_for_equal_input() {
    let base = |target| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_tab_projection(tab_projection(target))
    };

    assert!(base(1).same_tab_projection_as(&base(1)));
}

#[path = "tests/projection_search_context.rs"]
mod projection_search_context;
use projection_search_context::{command_projection, tab_projection};
