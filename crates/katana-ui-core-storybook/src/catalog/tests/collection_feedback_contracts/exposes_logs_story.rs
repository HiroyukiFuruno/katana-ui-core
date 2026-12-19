use super::*;

#[test]
fn diagnostics_list_story_exposes_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "diagnostics-list")
        .ok_or("diagnostics-list page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "lint result",
            "editor inline",
            "tool result",
            "empty",
            "loading",
            "bulk fix",
            "Virtualization"
        ],
        StoryPresetLabels::for_page("diagnostics-list")
    );
    for preset in StoryPresetLabels::for_page("diagnostics-list") {
        assert!(
            details.preset.contains(preset),
            "diagnostics-list detail preset lacks {preset}"
        );
    }
    for setting in [
        "group_by",
        "sort_by",
        "severity_filter",
        "bulk_action",
        "fix_preview",
    ] {
        assert!(
            details.settings.contains(setting),
            "diagnostics-list settings inspector lacks {setting}"
        );
    }
    for action in [
        "diagnostic_fix_preview",
        "diagnostic_bulk_preview",
        "diagnostic_select_error",
        "diagnostic_apply_fix",
    ] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "diagnostics-list callback log lacks action {action}"
        );
    }
    Ok(())
}

#[test]
fn dynamic_array_editor_story_exposes_real_actions_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "dynamic-array-editor")
        .ok_or("dynamic-array-editor page missing")?;
    let root = story.tree.root();

    assert_eq!(3, root.props().interaction.item_count);
    assert!(
        root.children()
            .iter()
            .any(|it| it.props().label == "Add row")
    );
    assert!(
        root.children()
            .iter()
            .any(|it| it.props().label == "Remove row")
    );
    assert!(
        root.children()
            .iter()
            .any(|it| it.props().label == "Move row")
    );
    for action in ["array_add", "array_remove", "array_reorder"] {
        assert!(
            story
                .callback_logs
                .iter()
                .any(|it| it.action == action && it.after.contains("event=array_changed")),
            "dynamic-array-editor callback log lacks action {action}"
        );
    }
    Ok(())
}

#[test]
fn empty_state_story_exposes_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "empty-state")
        .ok_or("empty-state page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "explorer empty",
            "search no result",
            "diagnostics clean",
            "history empty",
            "error fallback",
            "heading",
            "body",
            "icon",
            "illustration"
        ],
        StoryPresetLabels::for_page("empty-state")
    );
    for preset in StoryPresetLabels::for_page("empty-state") {
        assert!(
            details.preset.contains(preset),
            "empty-state detail preset lacks {preset}"
        );
    }
    for setting in [
        "heading",
        "body",
        "icon",
        "illustration",
        "tone",
        "size",
        "alignment",
        "actions",
    ] {
        assert!(
            details.settings.contains(setting),
            "empty-state settings inspector lacks {setting}"
        );
    }
    for action in ["empty_state_primary", "empty_state_secondary"] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "empty-state callback log lacks action {action}"
        );
    }
    Ok(())
}
