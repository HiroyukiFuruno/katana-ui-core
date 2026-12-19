use super::*;

#[test]
fn virtualized_collection_pages_expose_range_settings_and_logs() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    for page in [
        "list",
        "selection-list",
        "tree-view",
        "command-palette",
        "diagnostics-list",
    ] {
        let story = examples
            .iter()
            .find(|it| it.page == page)
            .ok_or("virtualized collection page missing")?;
        let details = StoryDetailContent::from_example(story);
        assert!(
            StoryPresetLabels::for_page(page).contains(&"Virtualization"),
            "{page} preset lacks Virtualization"
        );
        for setting in [
            "enabled=true->false",
            "overscan",
            "row_height_provider",
            "visible_range",
        ] {
            assert!(
                details.settings.contains(setting),
                "{page} settings inspector lacks {setting}"
            );
        }
        assert!(
            story.callback_logs.iter().any(|it| {
                it.action.contains("virtualization_range")
                    && it.before.contains("visible_range=")
                    && it.before.contains("total_count=")
                    && it.after.contains("enabled=false")
            }),
            "{page} callback log lacks virtualization range and total count"
        );
    }
    Ok(())
}

#[test]
fn tree_view_story_exposes_marker_depth_and_trigger_contract() -> Result<(), &'static str> {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == "tree-view")
        .ok_or("tree-view page missing")?;
    let tree = &story.tree.root().props().tree;
    let depths: Vec<usize> = tree.nodes.iter().map(|it| it.depth).collect();

    assert_eq!(&[0, 1, 2], &depths[..]);
    assert!(tree.icons_visible, "tree-view markers should be visible");
    assert_eq!("<svg data-icon=\"branch\"/>", tree.directory_icon);
    assert_eq!("<svg data-icon=\"leaf\"/>", tree.file_icon);
    assert!(tree.line_display);
    assert_eq!(1, tree.line_width);
    assert_eq!(
        katana_ui_core::render_model::UiTreeLineStyle::Solid,
        tree.line_style
    );
    assert_eq!(
        katana_ui_core::render_model::UiTreeToggleTriggerArea::IconAndText,
        tree.toggle_trigger_area
    );
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action.starts_with("tree_")
                && it.action != "tree_view_virtualization_range"),
        "tree-view callback log lacks typed tree interaction action"
    );
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action == "tree_view_virtualization_range"),
        "tree-view callback log lacks virtualization range action"
    );
    Ok(())
}

#[path = "collection_feedback_contracts/chip_attachment_stories_expose.rs"]
mod chip_attachment_stories_expose;

#[path = "collection_feedback_contracts/exposes_logs_story.rs"]
mod exposes_logs_story;
