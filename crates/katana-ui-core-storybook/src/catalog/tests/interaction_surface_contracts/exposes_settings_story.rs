use super::*;

#[test]
fn context_menu_story_exposes_detail_settings_and_callback_log() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let context_menu = examples
        .iter()
        .find(|it| it.page == "context-menu")
        .ok_or("context-menu page missing")?;
    let labels = page_children(&examples, "context-menu").ok_or("context-menu page missing")?;
    let details = StoryDetailContent::from_example(context_menu);

    for preset in StoryPresetLabels::for_page("context-menu") {
        assert!(
            labels.iter().any(|it| it.contains(preset)),
            "context-menu preview lacks preset {preset}"
        );
    }
    for setting in [
        "context_menu.anchor=",
        "context_menu.placement_priority=",
        "context_menu.placement_used=",
        "context_menu.min_width=",
        "context_menu.max_height=",
        "item_kind=",
        "callback_log=",
    ] {
        assert!(
            details.settings.contains(setting),
            "context-menu settings inspector lacks {setting}"
        );
    }
    for action in [
        "context_menu_open",
        "context_menu_highlight",
        "context_menu_submenu",
        "context_menu_select",
    ] {
        assert!(
            context_menu
                .callback_logs
                .iter()
                .any(|it| it.action == action),
            "context-menu callback log lacks {action}"
        );
    }
    Ok(())
}

#[test]
fn split_pane_story_exposes_presets_settings_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "split-pane")
        .ok_or("split-pane page missing")?;
    let labels =
        page_descendant_labels(&examples, "split-pane").ok_or("split-pane page missing")?;
    let details = StoryDetailContent::from_example(story);

    assert_eq!(
        &[
            "axis vertical",
            "wide gap",
            "center alignment",
            "overflow scroll",
            "ratio percent",
            "min percent clamp",
            "max percent clamp",
            "reset percent",
            "wide handle",
            "keyboard resize mode"
        ],
        StoryPresetLabels::for_page("split-pane")
    );
    for preset in StoryPresetLabels::for_page("split-pane") {
        assert!(
            labels.iter().any(|it| it.contains(preset)),
            "split-pane preview lacks preset {preset}"
        );
        assert!(
            details.preset.contains(preset),
            "split-pane detail preset lacks {preset}"
        );
    }
    for setting in [
        "axis=",
        "gap=",
        "alignment=",
        "overflow=",
        "ratio_percent=",
        "min_percent=",
        "max_percent=",
        "reset_percent=",
        "handle_width_px=",
        "resize_mode=",
        "children=",
        "nested=",
    ] {
        assert!(
            details.settings.contains(setting),
            "split-pane settings inspector lacks {setting}"
        );
    }
    for action in [
        "split_pane_resized",
        "split_pane_keyboard_resize",
        "split_pane_reset",
        "split_pane_drag_start",
        "split_pane_drag_end",
        "split_pane_clamped",
    ] {
        assert!(
            story.callback_logs.iter().any(|it| it.action == action),
            "split-pane callback log lacks action {action}"
        );
        assert!(
            details.settings.contains(action),
            "split-pane settings inspector lacks action {action}"
        );
    }
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action == "split_pane_clamped" && it.after.contains("clamped=true")),
        "split-pane callback log lacks clamp evidence"
    );
    Ok(())
}
