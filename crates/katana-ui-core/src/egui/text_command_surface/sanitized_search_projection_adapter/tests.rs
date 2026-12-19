use super::super::sanitized_search_projection::{
    SanitizedSearchControlPresentation, SanitizedSearchLocalizedPresentation,
    SanitizedSearchOperationPresentation, SanitizedSearchProjectionBuilder,
    SanitizedSearchResultSummaryPresentation, SanitizedSearchTarget,
    SanitizedSearchTextPresentation, SanitizedSearchUnavailablePresentation,
};
use super::SanitizedSearchPresentation;
use crate::molecule::command_chrome::CommandChromeCapability;
use crate::molecule::structured::ReplaceMode;

fn text(value: &str) -> SanitizedSearchTextPresentation {
    SanitizedSearchTextPresentation::new(value, format!("{value} ⭐️"), format!("{value} ⭐️"))
}

fn localized() -> SanitizedSearchLocalizedPresentation {
    SanitizedSearchLocalizedPresentation::new(
        SanitizedSearchControlPresentation::new(
            text("検索"),
            text("検索語"),
            text("置換"),
            text("大文字小文字"),
            text("単語"),
            text("正規表現"),
        ),
        SanitizedSearchOperationPresentation::new(
            text("前へ"),
            text("次へ"),
            text("置換"),
            text("すべて置換"),
            text("閉じる"),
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

#[test]
fn maps_required_localized_presentation_without_generated_fallbacks() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized())
        .close_enabled(true)
        .close_target(SanitizedSearchTarget::from_opaque_bytes([1]))
        .next_enabled(true)
        .next_target(SanitizedSearchTarget::from_opaque_bytes([2]))
        .replace_all_enabled(true)
        .replace_all_target(SanitizedSearchTarget::from_opaque_bytes([3]))
        .build()
        .expect("検証済み");

    let presentation = SanitizedSearchPresentation::from(&projection);

    assert_eq!(presentation.label, "検索");
    assert_eq!(presentation.value.strings.strip.visible, "検索");
    assert_eq!(presentation.value.strings.query.visible, "検索語");
    assert_eq!(presentation.value.strings.replace.visible, "置換");
    assert_eq!(presentation.value.strings.next.visible, "次へ");
    assert_eq!(presentation.value.strings.next.tooltip, "次へ ⭐️");
    assert_eq!(
        presentation.value.strings.next.accessibility_label,
        "次へ ⭐️"
    );
    assert_eq!(
        presentation.value.strings.result_summary.empty,
        "検索待機 ⭐️"
    );
    assert_eq!(presentation.value.replace_mode, ReplaceMode::Visible);
    assert_eq!(presentation.value.query, "");
    assert_eq!(presentation.value.replace_value, "");
    assert_eq!(presentation.value.result_count, None);
    assert_eq!(presentation.value.active_index, None);
    assert!(!presentation.value.options.match_case);
    assert!(!presentation.value.options.whole_word);
    assert!(!presentation.value.options.use_regex);
    assert_localized_capabilities(&presentation.value);
}

fn assert_localized_capabilities(
    presentation: &crate::molecule::command_chrome::CommandChromeSearchPresentation,
) {
    assert!(matches!(
        presentation.capabilities.navigation,
        CommandChromeCapability::Available
    ));
    assert!(matches!(
        presentation.capabilities.replace,
        CommandChromeCapability::Available
    ));
    assert!(matches!(
        presentation.capabilities.close,
        CommandChromeCapability::Available
    ));
    assert_eq!(
        presentation.capabilities.regex.disabled_reason(),
        Some("正規表現は利用不可 ⭐️")
    );
}

#[test]
fn disabled_capabilities_consume_localized_unavailable_reasons() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized())
        .build()
        .expect("検証済み");

    let presentation = SanitizedSearchPresentation::from(&projection).value;

    assert_eq!(
        presentation.capabilities.navigation.disabled_reason(),
        Some("移動は利用不可 ⭐️")
    );
    assert_eq!(
        presentation.capabilities.replace.disabled_reason(),
        Some("置換は利用不可 ⭐️")
    );
    assert_eq!(
        presentation.capabilities.close.disabled_reason(),
        Some("閉じる操作は利用不可 ⭐️")
    );
    assert_eq!(presentation.replace_mode, ReplaceMode::Hidden);
}

#[test]
fn regex_projection_enables_regex_presentation_from_generic_projection() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized())
        .regex_target(SanitizedSearchTarget::from_opaque_bytes([9]))
        .build()
        .expect("検証済み");

    let presentation = SanitizedSearchPresentation::from(&projection).value;

    assert!(!presentation.options.use_regex);
    assert!(matches!(
        presentation.capabilities.regex,
        CommandChromeCapability::Available
    ));
}

#[test]
fn maps_host_projected_option_state_without_inference_from_targets() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized())
        .match_case_state(true)
        .match_case_target(SanitizedSearchTarget::from_opaque_bytes([1]))
        .whole_word_state(false)
        .whole_word_target(SanitizedSearchTarget::from_opaque_bytes([2]))
        .regex_state(true)
        .regex_target(SanitizedSearchTarget::from_opaque_bytes([3]))
        .build()
        .expect("検証済み");

    let options = SanitizedSearchPresentation::from(&projection).value.options;
    assert!(options.match_case);
    assert!(!options.whole_word);
    assert!(options.use_regex);
}

#[test]
fn target_absence_cannot_make_an_option_checked() {
    let projection = SanitizedSearchProjectionBuilder::new()
        .localized_presentation(localized())
        .match_case_state(true)
        .whole_word_state(true)
        .regex_state(true)
        .build()
        .expect("検証済み");

    let options = SanitizedSearchPresentation::from(&projection).value.options;
    assert!(!options.match_case);
    assert!(!options.whole_word);
    assert!(!options.use_regex);
}
