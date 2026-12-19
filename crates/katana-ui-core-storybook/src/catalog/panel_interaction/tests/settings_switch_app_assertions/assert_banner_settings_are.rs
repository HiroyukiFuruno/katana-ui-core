use super::*;

pub(in super::super) fn assert_banner_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in [
        "banner.severity",
        "banner.density",
        "banner.actions",
        "banner.details",
        "banner.dismissible",
        "banner.title",
        "banner.leading_icon",
        "banner.placement",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "banner"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "banner_settings_changed"
            }),
            "missing banner setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_card_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for option in ["card.label", "card.header", "card.footer", "card.padding"] {
        assert!(
            settings.iter().any(|it| {
                it.page == "card"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "card_settings_changed"
            }),
            "missing card setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_diagnostics_settings_are_switchable(
    settings: &[SettingsMutationReport],
) {
    for option in [
        "diagnostics.group_by",
        "diagnostics.sort_by",
        "diagnostics.severity_filter",
        "diagnostics.bulk_action",
        "diagnostics.fix_preview",
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == "diagnostics-list"
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == "diagnostics_list_settings_changed"
            }),
            "missing diagnostics-list setting mutation for {option}"
        );
    }
}

pub(in super::super) fn assert_chip_settings_are_switchable(settings: &[SettingsMutationReport]) {
    for (page, option, event) in [
        ("chip", "chip.label", "chip_settings_changed"),
        ("chip", "chip.leading_icon", "chip_settings_changed"),
        ("chip", "chip.trailing_icon", "chip_settings_changed"),
        ("chip", "chip.variant", "chip_settings_changed"),
        ("chip", "chip.tone", "chip_settings_changed"),
        ("chip", "chip.size", "chip_settings_changed"),
        ("chip", "chip.interactive", "chip_settings_changed"),
        ("chip", "chip.selected", "chip_settings_changed"),
        ("chip", "chip.disabled", "chip_settings_changed"),
        ("chip", "chip.dismissible", "chip_settings_changed"),
        ("chip", "chip.a11y_label", "chip_settings_changed"),
        ("chip", "chip.focused", "chip_settings_changed"),
        (
            "attachment-chip",
            "attachment.name",
            "attachment_chip_settings_changed",
        ),
        (
            "attachment-chip",
            "attachment.meta",
            "attachment_chip_settings_changed",
        ),
        (
            "attachment-chip",
            "attachment.thumbnail",
            "attachment_chip_settings_changed",
        ),
        (
            "attachment-chip",
            "attachment.status",
            "attachment_chip_settings_changed",
        ),
        (
            "attachment-chip",
            "attachment.progress",
            "attachment_chip_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.label",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.chip_count",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.wrap",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.overflow",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.reorder",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.gap",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.available_width",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.overflow_trigger_width",
            "chip_group_settings_changed",
        ),
        (
            "chip-group",
            "chip_group.hidden_count",
            "chip_group_settings_changed",
        ),
    ] {
        assert!(
            settings.iter().any(|it| {
                it.page == page
                    && it.option.name == option
                    && it.action == format!("set_{option}")
                    && it.event == event
            }),
            "missing chip setting mutation for {page} {option}"
        );
    }
}
