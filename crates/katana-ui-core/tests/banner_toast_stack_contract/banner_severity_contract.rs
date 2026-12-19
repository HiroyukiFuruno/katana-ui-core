use super::*;

#[test]
fn banner_severity_drives_icon_tone_and_role() {
    let warning = Banner::new("保存に失敗しました").severity(BannerSeverity::Warning);
    let contract = warning.visual_contract();

    assert_eq!(Some("alert-triangle".to_string()), contract.icon);
    assert_eq!(UiTone::Warning, contract.tone);
    assert_eq!(BannerAccessibilityRole::Alert, contract.role);
    assert_eq!(BannerLiveRegion::Assertive, contract.live_region);
    let node = UiNode::from(warning);
    assert_eq!(UiNodeKind::Banner, node.kind());
    assert_eq!("alert", node.props().interaction.value);
    let custom = Banner::new("接続先を確認してください")
        .severity(BannerSeverity::Danger)
        .leading_icon("plug-disconnected")
        .visual_contract();
    assert_eq!(Some("plug-disconnected".to_string()), custom.icon);
    assert_eq!(UiTone::Danger, custom.tone);
}

#[test]
fn banner_severity_value_contract_covers_all_tones_icons_roles_and_live_regions() {
    for (severity, tone, icon, role, live_region) in [
        (
            BannerSeverity::Info,
            UiTone::Accent,
            Some("info".to_string()),
            BannerAccessibilityRole::Status,
            BannerLiveRegion::Polite,
        ),
        (
            BannerSeverity::Success,
            UiTone::Success,
            Some("check".to_string()),
            BannerAccessibilityRole::Status,
            BannerLiveRegion::Polite,
        ),
        (
            BannerSeverity::Warning,
            UiTone::Warning,
            Some("alert-triangle".to_string()),
            BannerAccessibilityRole::Alert,
            BannerLiveRegion::Assertive,
        ),
        (
            BannerSeverity::Danger,
            UiTone::Danger,
            Some("alert-octagon".to_string()),
            BannerAccessibilityRole::Alert,
            BannerLiveRegion::Assertive,
        ),
        (
            BannerSeverity::Neutral,
            UiTone::Neutral,
            None,
            BannerAccessibilityRole::Status,
            BannerLiveRegion::Polite,
        ),
    ] {
        assert_eq!(tone, severity.tone());
        assert_eq!(icon, severity.default_icon());
        assert_eq!(role, severity.role());
        assert_eq!(live_region, severity.live_region());
    }
    assert_eq!("status", BannerAccessibilityRole::Status.as_str());
}

#[test]
fn banner_dismiss_and_details_emit_typed_events() {
    let mut banner = Banner::new("添付サイズが上限を超えています")
        .dismissible(true)
        .expanded_details("上限は 20MB です");
    let second = Banner::new("別の告知").dismissible(true);

    let toggle_events = banner.apply_action(BannerCommand::ToggleDetails);
    assert!(matches!(
        toggle_events.as_slice(),
        [BannerEvent::BannerDetailsToggled { open: true, .. }]
    ));
    assert!(banner.state().details_open);
    let dismiss_events = banner.apply_action(BannerCommand::Dismiss);
    assert!(matches!(
        dismiss_events.as_slice(),
        [BannerEvent::BannerDismissed { .. }]
    ));
    assert!(!banner.state().visible);
    assert!(second.state().visible);
    assert_ne!(banner.state_id(), second.state_id());
}

#[test]
fn banner_details_open_renders_detail_child_and_visual_contract_counts() {
    let mut banner = Banner::new("保存に失敗しました")
        .severity(BannerSeverity::Danger)
        .title("保存できません")
        .dismissible(true)
        .density(BannerDensity::Compact)
        .placement_hint(BannerPlacementHint::Sticky)
        .expanded_details("権限と保存先を確認してください")
        .action(BannerAction::new(
            "retry",
            "再試行",
            BannerActionKind::Primary,
        ))
        .action(BannerAction::new(
            "details",
            "詳細",
            BannerActionKind::Secondary,
        ));
    let _ = banner.apply_action(BannerCommand::ToggleDetails);
    let contract = banner.visual_contract();
    let node = UiNode::from(banner);

    assert_eq!(2, contract.action_count);
    assert!(contract.dismissible);
    assert!(contract.details_available);
    assert_eq!(BannerDensity::Compact, contract.density);
    assert_eq!(BannerPlacementHint::Sticky, contract.placement_hint);
    assert!(
        node.children()
            .iter()
            .any(|it| it.props().label == "保存できません")
    );
    assert!(
        node.children()
            .iter()
            .any(|it| it.props().label == "権限と保存先を確認してください")
    );
    assert!(node.children().iter().any(|it| {
        it.kind() == UiNodeKind::Button
            && it.props().label == "再試行"
            && it.props().variant == UiVariant::Filled
    }));
    assert!(node.children().iter().any(|it| {
        it.kind() == UiNodeKind::Button
            && it.props().label == "詳細"
            && it.props().variant == UiVariant::Text
    }));
}

#[test]
fn banner_noop_commands_and_callback_log_are_explicit() {
    let mut banner = Banner::new("Passive");

    assert!(banner.apply_action(BannerCommand::Dismiss).is_empty());
    assert!(banner.apply_action(BannerCommand::ToggleDetails).is_empty());
    assert!(
        banner
            .apply_action(BannerCommand::PressAction("missing".to_string()))
            .is_empty()
    );
    assert!(!banner.state().details_open);
    assert!(banner.callback_log().is_empty());
}
