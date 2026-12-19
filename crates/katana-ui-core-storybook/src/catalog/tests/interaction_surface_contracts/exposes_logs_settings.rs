use super::*;

#[test]
fn drag_and_drop_story_exposes_preset_specific_settings_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let drag_and_drop = examples
        .iter()
        .find(|it| it.page == "drag-and-drop")
        .ok_or("drag-and-drop page missing")?;
    let labels = page_children(&examples, "drag-and-drop").ok_or("drag-and-drop page missing")?;
    let details = StoryDetailContent::from_example(drag_and_drop);

    assert_eq!(5, labels.len());
    for preset in StoryPresetLabels::for_page("drag-and-drop") {
        assert!(
            labels.iter().any(|it| it.contains(preset)),
            "drag-and-drop preview lacks preset {preset}"
        );
    }
    for setting in ["accept=", "autoscroll=", "keyboard_draggable="] {
        assert!(
            labels.iter().all(|it| it.contains(setting)),
            "drag-and-drop preview lacks setting {setting}"
        );
        assert!(
            drag_and_drop
                .callback_logs
                .iter()
                .all(|it| it.before.contains(setting) || it.after.contains(setting)),
            "drag-and-drop logs lack setting {setting}"
        );
    }
    assert!(details.settings.contains("accept="));
    assert!(details.settings.contains("autoscroll="));
    assert!(details.settings.contains("keyboard_draggable="));
    for event in [
        "DragStart",
        "DragMove",
        "DragEnter",
        "Drop",
        "DragCancel",
        "DragEnd",
    ] {
        assert!(
            drag_and_drop
                .callback_logs
                .iter()
                .any(|it| it.after.contains(event)),
            "drag-and-drop logs lack event {event}"
        );
    }
    assert!(
        drag_and_drop
            .callback_logs
            .iter()
            .any(|it| it.action == "file_drop_accept" && it.after.contains("os/file-list")),
        "file drop log must expose the OS file-list payload"
    );
    Ok(())
}

#[test]
fn toolbar_story_exposes_overflow_split_settings_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "toolbar")
        .ok_or("toolbar page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "overflow menu",
            "split action",
            "display mode",
            "density",
            "accelerator",
            "context anchor",
            "action priority",
            "action accelerator",
            "action split",
            "action group",
            "action tooltip",
            "action a11y",
            "action disabled",
            "group label",
            "group divider",
            "split disabled",
            "split tooltip",
            "split a11y"
        ],
        StoryPresetLabels::for_page("toolbar")
    );
    for setting in [
        "toolbar.display_mode",
        "toolbar.density",
        "toolbar.overflow_strategy",
        "toolbar.context_menu_anchor",
        "toolbar.action_priority",
        "toolbar.action_accelerator",
        "toolbar.action_split",
        "toolbar.action_group",
        "toolbar.action_tooltip",
        "toolbar.action_a11y",
        "toolbar.action_disabled",
        "toolbar.group_label",
        "toolbar.group_divider",
        "toolbar.split_disabled",
        "toolbar.split_tooltip",
        "toolbar.split_a11y",
    ] {
        assert!(
            details.settings.contains(setting),
            "toolbar settings inspector lacks {setting}"
        );
    }
    for action in ["toolbar_overflow_plan", "toolbar_split_open"] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "toolbar callback log lacks {action}"
        );
    }
    Ok(())
}
