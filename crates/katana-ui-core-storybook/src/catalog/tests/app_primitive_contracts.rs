use super::*;

#[test]
fn banner_story_exposes_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "banner")
        .ok_or("banner page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "保存失敗",
            "adapter 未接続",
            "添付サイズ超過",
            "成功通知",
            "details 展開",
            "title 表示",
            "leading icon",
            "sticky placement"
        ],
        StoryPresetLabels::for_page("banner")
    );
    for preset in StoryPresetLabels::for_page("banner") {
        assert!(
            details.preset.contains(preset),
            "banner detail preset lacks {preset}"
        );
    }
    for setting in [
        "severity",
        "density",
        "actions",
        "details",
        "dismissible",
        "title",
        "leading_icon",
        "placement",
    ] {
        assert!(
            details.settings.contains(setting),
            "banner settings inspector lacks {setting}"
        );
    }
    for action in [
        "banner_toggle_details",
        "banner_primary_action",
        "banner_dismiss",
    ] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "banner callback log lacks action {action}"
        );
    }
    Ok(())
}

#[test]
fn status_bar_story_exposes_multi_segment_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "status-bar")
        .ok_or("status-bar page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "editor status bar",
            "chat usage bar",
            "linter summary",
            "progress segment",
            "popover segment",
            "single message",
            "severity tone",
            "dismiss action",
            "segment a11y"
        ],
        StoryPresetLabels::for_page("status-bar")
    );
    for preset in StoryPresetLabels::for_page("status-bar") {
        assert!(
            details.preset.contains(preset),
            "status-bar detail preset lacks {preset}"
        );
    }
    for setting in [
        "mode",
        "segments",
        "density",
        "message",
        "severity",
        "dismiss",
        "segment_a11y",
    ] {
        assert!(
            details.settings.contains(setting),
            "status-bar settings inspector lacks {setting}"
        );
    }
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action == "status_bar_segment_popover")
    );
    Ok(())
}

#[path = "app_primitive_contracts/presets_settings.rs"]
mod presets_settings;
