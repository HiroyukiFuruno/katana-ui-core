use katana_ui_core::molecule::{
    CommandPalette, DiagnosticsList, EmptyState, EmptyStateAction, EmptyStateActionId,
    EmptyStateAlignment, EmptyStateContractViolation, EmptyStateEvent, EmptyStateSize,
    EmptyStateTone, SearchBox, SelectionList, TreeView,
};

use katana_ui_core::render_model::{UiNodeKind, UiTone, UiTree, UiVariant};

#[test]
fn live_region_payload_is_exposed_as_accessibility_label() {
    let empty = EmptyState::new("No results").tone(EmptyStateTone::Warning);
    let tree = UiTree::new(empty.clone());

    assert_eq!("Warning: No results", empty.announce_payload());
    assert_eq!(
        "Warning: No results",
        tree.root().props().accessibility_label
    );
}

#[test]
fn icon_illustration_leading_alignment_and_state_id_render_independently() {
    let icon = EmptyState::new("Icon")
        .icon("folder")
        .alignment(EmptyStateAlignment::Leading);
    let icon_id = icon.state_id().clone();
    let icon_tree = UiTree::new(icon);
    assert_eq!(icon_id, icon_tree.root().props().state_id);
    assert!(
        icon_tree
            .root()
            .children()
            .iter()
            .any(|node| node.kind() == UiNodeKind::Icon && node.props().label == "folder")
    );
    assert_eq!(
        katana_ui_core::render_model::UiJustifyContent::Start,
        icon_tree.root().props().common.justify_content
    );

    let illustration_tree =
        UiTree::new(EmptyState::new("Illustration").illustration("empty-folder"));
    assert!(
        illustration_tree
            .root()
            .children()
            .iter()
            .any(|node| node.kind() == UiNodeKind::Icon && node.props().label == "empty-folder")
    );
}

#[test]
fn empty_state_embeds_without_parent_state_conflict() {
    let tree = UiTree::new(
        SelectionList::new("Filtered").child(
            EmptyState::new("No matching items")
                .primary_action(EmptyStateAction::new("clear", "Clear filter")),
        ),
    );
    let empty = &tree.root().children()[0];

    assert_eq!(UiNodeKind::EmptyState, empty.kind());
    assert_ne!(tree.root().props().state_id, empty.props().state_id);
}

#[test]
fn empty_state_embeds_in_required_empty_hosts_with_distinct_state() {
    assert_embedded_empty_state(UiTree::new(
        DiagnosticsList::new("Diagnostics").empty_slot(EmptyState::new("No diagnostics")),
    ));
    assert_embedded_empty_state(UiTree::new(
        TreeView::new("Tree").child(EmptyState::new("No files")),
    ));
    assert_embedded_empty_state(UiTree::new(
        CommandPalette::new("Commands").child(EmptyState::new("No commands")),
    ));
    assert_embedded_empty_state(UiTree::new(
        SearchBox::new("Search").child(EmptyState::new("No results")),
    ));
}

fn assert_embedded_empty_state(tree: UiTree) {
    let empty = tree
        .root()
        .children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::EmptyState);
    assert!(
        empty.is_some(),
        "required host must render EmptyState child"
    );
    let Some(empty) = empty else {
        return;
    };

    assert_ne!(tree.root().props().state_id, empty.props().state_id);
}

#[path = "empty_state_contract/actions_not_render.rs"]
mod actions_not_render;
