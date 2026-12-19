use super::*;

pub(super) fn search_text(value: &str) -> SanitizedSearchTextPresentation {
    SanitizedSearchTextPresentation::new(value, format!("{value}-tooltip"), format!("{value}-a11y"))
}

pub(super) fn search_localized() -> SanitizedSearchLocalizedPresentation {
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
            search_text("次へ"),
            search_text("置換"),
            search_text("すべて置換"),
            search_text("閉じる"),
        ),
        SanitizedSearchResultSummaryPresentation::new("待機", "一致なし", "1", "{i}", "{n}"),
        SanitizedSearchUnavailablePresentation::new("regex", "replace", "move", "close"),
    )
}

pub(super) fn search_projection_full()
-> katana_ui_core::egui::text_command_surface::SanitizedSearchProjection {
    SanitizedSearchProjectionBuilder::new()
        .localized_presentation(search_localized())
        .query_target(
            SanitizedSearchTarget::from_opaque_bytes([1])
                .with_text_capability(|_op, _value| Ok::<(), ()>(())),
        )
        .replacement_target(
            SanitizedSearchTarget::from_opaque_bytes([2])
                .with_text_capability(|_op, _value| Ok::<(), ()>(())),
        )
        .match_case_target(
            SanitizedSearchTarget::from_opaque_bytes([3])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .whole_word_target(
            SanitizedSearchTarget::from_opaque_bytes([4])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .regex_target(
            SanitizedSearchTarget::from_opaque_bytes([5])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .close_enabled(true)
        .close_target(
            SanitizedSearchTarget::from_opaque_bytes([6])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .next_enabled(true)
        .next_target(
            SanitizedSearchTarget::from_opaque_bytes([7])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .previous_enabled(true)
        .previous_target(
            SanitizedSearchTarget::from_opaque_bytes([8])
                .with_unit_capability(|_operation| Ok::<(), ()>(())),
        )
        .replace_enabled(true)
        .replace_target(
            SanitizedSearchTarget::from_opaque_bytes([9])
                .with_text_capability(|_op, _value| Ok::<(), ()>(())),
        )
        .replace_all_enabled(true)
        .replace_all_target(
            SanitizedSearchTarget::from_opaque_bytes([10])
                .with_text_capability(|_op, _value| Ok::<(), ()>(())),
        )
        .build()
        .expect("complete search projection")
}

pub(super) fn command_projection() -> SanitizedCommandProjection {
    let dropdown = SanitizedCommandDropdownItem::new(
        SanitizedCommandTarget::from_opaque_bytes([9, 10, 11]),
        1,
        "子",
    )
    .tooltip_text("子");

    let item =
        SanitizedCommandItem::new(SanitizedCommandTarget::from_opaque_bytes([1, 2]), 1, "実行")
            .dropdown_item(dropdown)
            .with_icon(UiIconProps::new("<svg/>"))
            .tooltip_text("実行")
            .visible_state(false);

    let group = SanitizedCommandGroup::new(1, "操作").item(item);
    SanitizedCommandProjection::new([group])
}

pub(super) fn input_base() -> SanitizedDocumentRootInput {
    SanitizedDocumentRootInput::new(
        1,
        SanitizedDocumentRootIdentity::from_opaque_bytes([1, 2, 3]),
        "本文",
        SanitizedDocumentRootStyleKey::Default,
    )
    .with_readonly(false)
    .with_command_projection(command_projection())
    .with_floating_command_projection(command_projection())
    .with_context_projection(context_projection())
    .with_tab_projection(tab_projection())
    .with_search_projection(search_projection_full())
}

#[test]
fn command_projection_debug_and_target_api_no_payload_leak() {
    let projection = command_projection();
    let debug = format!("{:?}", projection);
    assert!(debug.contains("SanitizedCommandProjection"));
    assert!(!debug.contains("[1, 2, 3]"));

    let target = SanitizedCommandTarget::from_opaque_bytes([0xde, 0xad, 0xbe, 0xef]);
    let callback_target = target.with_unit_capability(|| Ok::<(), ()>(()));
    assert_eq!(
        format!("{:?}", callback_target),
        "SanitizedCommandTarget(..)"
    );

    let identity = SanitizedDocumentRootIdentity::from_opaque_bytes([91, 92, 93]);
    assert_eq!(format!("{identity:?}"), "SanitizedDocumentRootIdentity(..)");
    assert!(!format!("{identity:?}").contains("91"));
}

#[test]
fn search_projection_rejects_enabled_without_target() {
    let error = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(search_localized())
        .next_enabled(true)
        .build()
        .expect_err("missing target should fail");

    assert!(matches!(
        error,
        SanitizedSearchProjectionBuildError::EnabledOperationWithoutTarget {
            operation: SanitizedSearchOperationSlot::Next,
        }
    ));
}

#[test]
fn search_projection_round_trip_build_complete() {
    let projection = search_projection_full();
    let _ = projection;
}
