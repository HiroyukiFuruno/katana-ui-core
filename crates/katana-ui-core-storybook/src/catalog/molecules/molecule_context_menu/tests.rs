use super::context_menu_story;
use crate::catalog::{StoryExample, StoryPresetLabels};
use katana_ui_core::render_model::{UiContextMenuItemKind, UiNodeKind};

#[test]
fn context_menu_story_exposes_required_presets_items_and_logs() {
    let story = context_menu_story();
    assert_eq!(UiNodeKind::ContextMenu, story.tree.root().kind());
    assert_context_menu_presets();
    assert_context_menu_item_kinds(&story);
    assert_context_menu_item_affordances(&story);
    assert_context_menu_logs(&story);
}

fn assert_context_menu_presets() {
    assert_eq!(
        &[
            "編集器右クリック",
            "explorer 空領域",
            "tab bar",
            "message 行",
            "leading icon + shortcut"
        ],
        StoryPresetLabels::for_page("context-menu")
    );
}

fn assert_context_menu_item_kinds(story: &StoryExample) {
    let items = &story.tree.root().props().context_menu.items;
    for kind in [
        UiContextMenuItemKind::Action,
        UiContextMenuItemKind::Toggle,
        UiContextMenuItemKind::Radio,
        UiContextMenuItemKind::Submenu,
        UiContextMenuItemKind::Section,
        UiContextMenuItemKind::Divider,
    ] {
        assert!(items.iter().any(|it| it.kind == kind));
    }
}

fn assert_context_menu_item_affordances(story: &StoryExample) {
    let items = &story.tree.root().props().context_menu.items;
    assert!(items.iter().any(|it| !it.leading_icon.is_empty()));
    assert!(items.iter().any(|it| !it.shortcut.is_empty()));
    assert!(items.iter().any(|it| it.disabled));
}

fn assert_context_menu_logs(story: &StoryExample) {
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action == "context_menu_open")
    );
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.after.contains("event="))
    );
}
