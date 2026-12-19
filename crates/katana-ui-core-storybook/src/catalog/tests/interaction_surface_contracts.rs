use super::*;

#[test]
fn closeable_tab_strip_story_exposes_settings_presets_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "closeable-tab-strip")
        .ok_or("closeable-tab-strip page missing")?;
    let labels = page_children(&examples, "closeable-tab-strip")
        .ok_or("closeable-tab-strip page missing")?;
    let details = StoryDetailContent::from_example(story);

    for preset in [
        "default", "overflow", "pinned", "groups", "dirty", "dragging",
    ] {
        assert!(
            labels.iter().any(|it| it.contains(preset)),
            "closeable-tab-strip preview lacks preset {preset}"
        );
        assert!(
            details.preset.contains(preset),
            "closeable-tab-strip details lack preset {preset}"
        );
    }
    for action in [
        "add_tab",
        "delete_tab",
        "pin_tab",
        "dirty_toggle",
        "group_toggle",
        "drag_tab",
        "overflow_open",
    ] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "closeable-tab-strip callback log lacks action {action}"
        );
        assert!(
            details.settings.contains(action),
            "closeable-tab-strip settings inspector lacks action {action}"
        );
    }
    for event in [
        "closeable_tab_added",
        "closeable_tab_closed",
        "closeable_tab_reordered",
        "closeable_tab_overflow_opened",
        "tab_dirty_changed",
    ] {
        assert!(
            story
                .callback_logs
                .iter()
                .any(|it| it.after.contains(event)),
            "closeable-tab-strip callback log lacks event {event}"
        );
    }
    Ok(())
}

#[path = "interaction_surface_contracts/exposes_logs_settings.rs"]
mod exposes_logs_settings;

#[path = "interaction_surface_contracts/exposes_settings_story.rs"]
mod exposes_settings_story;
