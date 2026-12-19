use super::*;

pub(super) fn context_projection() -> SanitizedContextMenuProjection {
    SanitizedContextMenuProjectionBuilder::new()
        .item(
            SanitizedContextMenuItem::new(
                SanitizedContextMenuTarget::from_opaque_bytes([11]),
                1,
                "貼り付け",
            )
            .with_icon(UiIconProps::new("<svg/>")),
        )
        .item(
            SanitizedContextMenuItem::new(
                SanitizedContextMenuTarget::from_opaque_bytes([12]),
                2,
                "コピー",
            )
            .submenu_item(
                SanitizedContextMenuItem::new(
                    SanitizedContextMenuTarget::from_opaque_bytes([13]),
                    0,
                    "サブ",
                )
                .enabled_state(false)
                .checked_state(true),
            ),
        )
        .build()
}

pub(super) fn tab_projection() -> SanitizedTabProjection {
    let tab = SanitizedTab::new(SanitizedTabTarget::from_opaque_bytes([1]), 1, "タブ")
        .with_icon(UiIconProps::new("<svg/>"))
        .with_capabilities(
            SanitizedTabCapabilities::new()
                .active_state(true)
                .dirty_state(true)
                .pinned_state(false)
                .close_state(true),
        )
        .with_close_presentation(SanitizedTabClosePresentation::new("×", "閉じる", "閉じる"));

    let _ = tab;
    SanitizedTabProjection::default()
}

#[test]
fn context_projection_debug_and_target_api_no_payload_leak() {
    let projection = context_projection();
    let debug = format!("{:?}", projection);
    assert!(debug.contains("SanitizedContextMenuProjection"));
    assert!(!debug.contains("[11, 12]"));

    let target = SanitizedContextMenuTarget::from_opaque_bytes([0xde, 0xad, 0xbe, 0xef]);
    let callback_target = target.with_unit_capability(|| Ok::<(), ()>(()));
    assert_eq!(
        format!("{:?}", callback_target),
        "SanitizedContextMenuTarget(..)"
    );
}

#[test]
fn tab_projection_debug_and_builder_contract() {
    let projection = tab_projection();
    let debug = format!("{:?}", projection);
    assert!(debug.contains("SanitizedTabProjection"));

    let tab_target = SanitizedTabTarget::from_opaque_bytes([0xde, 0xad]);
    assert_eq!(format!("{:?}", tab_target), "SanitizedTabTarget(..)");
}

#[test]
fn document_root_factory_synchronize_paths() {
    let factory = SanitizedDocumentRootFactory::new();
    let mut root = factory.retain(input_base()).expect("retain succeeds");

    let unchanged = input_base();
    assert!(
        !root
            .synchronize(unchanged)
            .expect("same revision keeps unchanged")
    );

    let stale = SanitizedDocumentRootInput::new(
        0,
        SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 3]),
        "本文",
        SanitizedDocumentRootStyleKey::Default,
    )
    .with_search_projection(search_projection_full());
    assert!(matches!(
        root.synchronize(stale),
        Err(SanitizedDocumentRootFactoryError::StaleRevision { .. })
    ));

    let changed = SanitizedDocumentRootInput::new(
        2,
        SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 3]),
        "更新本文",
        SanitizedDocumentRootStyleKey::Default,
    )
    .with_search_projection(search_projection_full());
    assert!(root.synchronize(changed).expect("higher revision updates"));
}
