use super::*;

#[test]
fn chip_attachment_stories_expose_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let chip = examples
        .iter()
        .find(|it| it.page == "chip")
        .ok_or("chip page missing")?;
    let attachment = examples
        .iter()
        .find(|it| it.page == "attachment-chip")
        .ok_or("attachment-chip page missing")?;
    let group = examples
        .iter()
        .find(|it| it.page == "chip-group")
        .ok_or("chip-group page missing")?;
    let chip_details = StoryDetailContent::from_example(chip);
    let attachment_details = StoryDetailContent::from_example(attachment);
    let group_details = StoryDetailContent::from_example(group);

    assert_eq!(
        &[
            "filter label",
            "leading filter icon",
            "trailing dismiss icon",
            "filled chip variant",
            "danger chip tone",
            "large chip size",
            "interactive chip",
            "selected chip",
            "disabled chip",
            "dismissible chip",
            "accessible chip label",
            "chip focus ring",
        ],
        StoryPresetLabels::for_page("chip")
    );
    assert_eq!(
        &[
            "file attachment",
            "image attachment",
            "url attachment",
            "uploading",
            "error retry",
            "name",
            "meta",
            "thumbnail"
        ],
        StoryPresetLabels::for_page("attachment-chip")
    );
    assert_eq!(
        &[
            "wrap",
            "overflow menu",
            "horizontal scroll",
            "reorder",
            "label",
            "chip count",
            "gap",
            "available width",
            "trigger width"
        ],
        StoryPresetLabels::for_page("chip-group")
    );
    for setting in [
        "chip.label",
        "chip.leading_icon",
        "chip.trailing_icon",
        "chip.variant",
        "chip.tone",
        "chip.size",
        "chip.interactive",
        "chip.selected",
        "chip.disabled",
        "chip.dismissible",
        "chip.a11y_label",
        "chip.focused",
    ] {
        assert!(
            chip_details.settings.contains(setting),
            "chip settings inspector lacks {setting}"
        );
    }
    for setting in [
        "attachment.kind",
        "attachment.name",
        "attachment.meta",
        "attachment.thumbnail",
        "attachment.status",
        "attachment.progress",
        "attachment.retry",
    ] {
        assert!(
            attachment_details.settings.contains(setting),
            "attachment-chip settings inspector lacks {setting}"
        );
    }
    for setting in [
        "chip_group.label",
        "chip_group.chip_count",
        "chip_group.wrap",
        "chip_group.overflow",
        "chip_group.reorder",
        "chip_group.gap",
        "chip_group.available_width",
        "chip_group.overflow_trigger_width",
        "chip_group.hidden_count",
    ] {
        assert!(
            group_details.settings.contains(setting),
            "chip-group settings inspector lacks {setting}"
        );
    }
    assert!(
        chip.callback_logs
            .iter()
            .any(|it| it.action == "chip_dismiss")
    );
    assert!(
        attachment
            .callback_logs
            .iter()
            .any(|it| it.action == "attachment_status")
    );
    assert!(
        group
            .callback_logs
            .iter()
            .any(|it| it.action == "chip_group_overflow")
    );
    Ok(())
}
