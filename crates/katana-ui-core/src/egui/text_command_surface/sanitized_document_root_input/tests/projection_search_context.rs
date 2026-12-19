use super::*;

pub(super) fn search_text(value: &str) -> SanitizedSearchTextPresentation {
    SanitizedSearchTextPresentation::new(value, format!("{value} ⭐️"), format!("{value} ⭐️"))
}

pub(super) fn localized_search(next: &str) -> SanitizedSearchLocalizedPresentation {
    SanitizedSearchLocalizedPresentation::new(
        SanitizedSearchControlPresentation::new(
            search_text("検索"),
            search_text("検索語"),
            search_text("置換"),
            search_text("大文字小文字"),
            search_text("単語"),
            search_text("正規表現"),
        ),
        SanitizedSearchOperationPresentation::new(
            search_text("前へ"),
            search_text(next),
            search_text("置換"),
            search_text("すべて置換"),
            search_text("閉じる"),
        ),
        SanitizedSearchResultSummaryPresentation::new(
            "検索待機 ⭐️",
            "一致なし ⭐️",
            "一件 ⭐️",
            "位置 ⭐️",
            "件数 ⭐️",
        ),
        SanitizedSearchUnavailablePresentation::new(
            "正規表現は利用不可 ⭐️",
            "置換は利用不可 ⭐️",
            "移動は利用不可 ⭐️",
            "閉じる操作は利用不可 ⭐️",
        ),
    )
}

pub(super) fn search_projection(target: u8) -> super::super::SanitizedSearchProjection {
    SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized_search("次へ"))
        .next_enabled(true)
        .next_target(SanitizedSearchTarget::from_opaque_bytes([target]))
        .build()
        .expect("localized search projection is valid")
}

pub(super) fn context_projection(target: u8) -> super::super::SanitizedContextMenuProjection {
    SanitizedContextMenuProjectionBuilder::new()
        .item(SanitizedContextMenuItem::new(
            SanitizedContextMenuTarget::from_opaque_bytes([target]),
            1,
            "表示",
        ))
        .build()
}

#[test]
fn search_builder_is_retained_without_a_public_getter() {
    let base = |target| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_search_projection(search_projection(target))
    };

    assert!(base(1).same_search_projection_as(&base(1)));
    assert!(!base(1).same_search_projection_as(&base(2)));
}

#[test]
fn context_projection_comparison_is_equal_for_equal_input() {
    let base = |target| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_context_projection(context_projection(target))
    };

    assert!(base(1).same_context_projection_as(&base(1)));
}

pub(super) fn command_projection(target: u8) -> SanitizedCommandProjection {
    SanitizedCommandProjection::new([SanitizedCommandGroup::new(1, "操作").item(
        SanitizedCommandItem::new(
            SanitizedCommandTarget::from_opaque_bytes([target]),
            1,
            "実行",
        ),
    )])
}

#[test]
fn context_projection_comparison_rejects_different_or_missing_input() {
    let base = |target| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_context_projection(context_projection(target))
    };

    assert!(!base(1).same_context_projection_as(&base(2)));
    assert!(
        !base(1).same_context_projection_as(&SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        ))
    );
}

pub(super) fn tab_projection(target: u8) -> SanitizedTabProjection {
    SanitizedTabProjection::new([SanitizedTabGroup::new(
        crate::egui::text_command_surface::sanitized_document_root::sanitized_tab_projection::SanitizedTabGroupTarget::from_opaque_bytes([1]),
        1,
        "タブ",
    )
    .tab(SanitizedTab::new(
        SanitizedTabTarget::from_opaque_bytes([target]),
        1,
        "編集",
    ))])
}

#[test]
fn tab_projection_comparison_rejects_different_or_missing_input() {
    let base = |target| {
        SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        )
        .with_tab_projection(tab_projection(target))
    };

    assert!(!base(1).same_tab_projection_as(&base(2)));
    assert!(
        !base(1).same_tab_projection_as(&SanitizedDocumentRootInput::new(
            1,
            SanitizedDocumentRootIdentity::from_opaque_bytes([9]),
            "本文",
            SanitizedDocumentRootStyleKey::default(),
        ))
    );
}
