use super::*;

#[test]
fn settings_list_story_exposes_presets_settings_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "settings-list")
        .ok_or("settings-list page missing")?;
    let labels = page_children(&examples, "settings-list").ok_or("settings-list page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "app settings",
            "chat settings",
            "lint settings",
            "dirty 表示",
            "query filter",
            "reset",
            "label",
            "section label",
            "section description",
            "section icon",
            "field count",
            "section footer",
            "section collapse",
            "default collapsed",
            "field label",
            "field description",
            "control options",
            "custom control",
            "set value"
        ],
        StoryPresetLabels::for_page("settings-list")
    );
    for preset in StoryPresetLabels::for_page("settings-list") {
        assert!(
            details.preset.contains(preset),
            "settings-list detail preset lacks {preset}"
        );
    }
    for label in [
        "App settings",
        "Chat settings",
        "Lint settings",
        "Format on save",
        "Model",
        "Tags",
        "Custom action",
    ] {
        assert!(
            labels.iter().any(|it| it.contains(label)),
            "settings-list preview lacks {label}"
        );
    }
    for setting in [
        "density",
        "dirty_visualization",
        "query",
        "sections",
        "settings_list.label",
        "settings_list.section_label",
        "settings_list.section_description",
        "settings_list.section_icon",
        "settings_list.field_count",
        "settings_list.section_footer",
        "settings_list.section_collapsible",
        "settings_list.default_collapsed",
        "settings_list.field_label",
        "settings_list.field_description",
        "control_kind",
        "settings_list.control_options",
        "settings_list.custom_control",
        "settings_list.set_value",
        "reset",
    ] {
        assert!(
            details.settings.contains(setting),
            "settings-list settings inspector lacks {setting}"
        );
    }
    for action in [
        "settings_query_filter",
        "settings_update_field",
        "settings_toggle_section",
        "settings_route_child_event",
        "settings_reset_field",
    ] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "settings-list callback log lacks action {action}"
        );
    }
    Ok(())
}

#[path = "settings_and_panel_contracts/exposes_panel_story.rs"]
mod exposes_panel_story;
