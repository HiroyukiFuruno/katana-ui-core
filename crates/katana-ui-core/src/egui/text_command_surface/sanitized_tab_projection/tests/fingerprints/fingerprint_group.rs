use super::*;

#[test]
fn group_fingerprint_tracks_target_and_capabilities() {
    let base = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([1]),
        0,
        "root",
    )
    .with_capabilities(SanitizedTabGroupCapabilities::new())
    .tab(SanitizedTab::new(
        SanitizedTabTarget::from_opaque_bytes([11]),
        1,
        "Tab",
    ))]);
    let target_changed = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([2]),
        0,
        "root",
    )
    .with_capabilities(SanitizedTabGroupCapabilities::new())
    .tab(SanitizedTab::new(
        SanitizedTabTarget::from_opaque_bytes([11]),
        1,
        "Tab",
    ))]);
    let capability_changed = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([1]),
        0,
        "root",
    )
    .with_capabilities(
        SanitizedTabGroupCapabilities::new()
            .collapse_state(true)
            .menu_state(true),
    )
    .tab(SanitizedTab::new(
        SanitizedTabTarget::from_opaque_bytes([11]),
        1,
        "Tab",
    ))]);

    assert_ne!(
        base.stable_fingerprint(),
        target_changed.stable_fingerprint()
    );
    assert_ne!(
        base.stable_fingerprint(),
        capability_changed.stable_fingerprint()
    );
}

#[test]
fn nested_group_targets_remain_distinct_without_public_readback() {
    let first = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "root",
    )
    .group(SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([1]),
        0,
        "nested",
    ))]);
    let second = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "root",
    )
    .group(SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([2]),
        0,
        "nested",
    ))]);

    assert_ne!(first.stable_fingerprint(), second.stable_fingerprint());
}

#[test]
fn close_presentation_fingerprint_distinguishes_absent_and_different_values() {
    let base = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "タブ",
    )
    .tab(SanitizedTab::new(
        SanitizedTabTarget::from_opaque_bytes([1]),
        0,
        "編集",
    ))]);
    let present = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "タブ",
    )
    .tab(
        SanitizedTab::new(SanitizedTabTarget::from_opaque_bytes([1]), 0, "編集")
            .with_close_presentation(SanitizedTabClosePresentation::new(
                "閉じる",
                "タブを閉じる",
                "編集タブを閉じる",
            )),
    )]);
    let visible_label_changed = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "タブ",
    )
    .tab(
        SanitizedTab::new(SanitizedTabTarget::from_opaque_bytes([1]), 0, "編集")
            .with_close_presentation(SanitizedTabClosePresentation::new(
                "閉じる別表記",
                "タブを閉じる",
                "編集タブを閉じる",
            )),
    )]);
    let tooltip_changed = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "タブ",
    )
    .tab(
        SanitizedTab::new(SanitizedTabTarget::from_opaque_bytes([1]), 0, "編集")
            .with_close_presentation(SanitizedTabClosePresentation::new(
                "閉じる",
                "別のツールチップ",
                "編集タブを閉じる",
            )),
    )]);
    let accessibility_label_changed = SanitizedTabProjection::new([SanitizedTabGroup::new(
        SanitizedTabGroupTarget::from_opaque_bytes([0]),
        0,
        "タブ",
    )
    .tab(
        SanitizedTab::new(SanitizedTabTarget::from_opaque_bytes([1]), 0, "編集")
            .with_close_presentation(SanitizedTabClosePresentation::new(
                "閉じる",
                "タブを閉じる",
                "別のアクセシビリティラベル",
            )),
    )]);

    let base_fingerprint = base.stable_fingerprint();
    assert_ne!(base_fingerprint, present.stable_fingerprint());
    assert_ne!(
        present.stable_fingerprint(),
        visible_label_changed.stable_fingerprint()
    );
    assert_ne!(
        present.stable_fingerprint(),
        tooltip_changed.stable_fingerprint()
    );
    assert_ne!(
        present.stable_fingerprint(),
        accessibility_label_changed.stable_fingerprint()
    );
}
