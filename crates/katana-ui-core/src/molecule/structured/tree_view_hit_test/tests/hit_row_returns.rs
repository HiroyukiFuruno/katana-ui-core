use super::*;

#[test]
fn hit_test_ignores_label_row() {
    let tree = sample_tree();

    let action = tree.hit_test(TreeViewHitTestInput {
        pointer_x: 0,
        pointer_y: 1,
        scroll_offset_y: 0,
    });

    assert_eq!(TreeViewAction::None, action);
}

#[test]
fn hit_test_returns_directory_toggle_for_directory_node() {
    let tree = sample_tree();

    let action = tree.hit_test(TreeViewHitTestInput {
        pointer_x: 0,
        pointer_y: 25,
        scroll_offset_y: 0,
    });

    assert_eq!(
        TreeViewAction::ToggleNode {
            node_id: "src".to_string()
        },
        action
    );
}

#[test]
fn hit_test_returns_file_selection_for_file_node() {
    let tree = sample_tree();

    let action = tree.hit_test(TreeViewHitTestInput {
        pointer_x: 0,
        pointer_y: 49,
        scroll_offset_y: 0,
    });

    assert_eq!(
        TreeViewAction::SelectNode {
            node_id: "src/lib.rs".to_string()
        },
        action
    );
}

#[test]
fn hit_target_returns_action_and_rendered_row_rect() {
    let tree = sample_tree();

    let target = tree.hit_target(
        TreeViewHitTestInput {
            pointer_x: 0,
            pointer_y: 49,
            scroll_offset_y: 0,
        },
        240,
    );
    assert!(matches!(
        target,
        Some(target)
            if target.node_id == "src/lib.rs"
                && target.action
                    == TreeViewAction::SelectNode {
                        node_id: "src/lib.rs".to_string()
                    }
                && target.hover_action
                    == TreeViewAction::HoverNode {
                        node_id: "src/lib.rs".to_string(),
                        hovered: true,
                    }
                && target.rect.x == 0
                && target.rect.y == 44
                && target.rect.width == 240
                && target.rect.height == TreeView::row_height()
    ));
}

#[test]
fn hit_target_accounts_for_scroll_offset() {
    let tree = sample_tree();

    let target = tree.hit_target(
        TreeViewHitTestInput {
            pointer_x: 0,
            pointer_y: 5,
            scroll_offset_y: 39,
        },
        240,
    );
    assert!(matches!(
        target,
        Some(target) if target.node_id == "src/lib.rs" && target.rect.y == 5
    ));
}

#[test]
fn row_height_matches_katana_explorer_contract() {
    assert_eq!(22, TreeView::row_height());
}

#[test]
fn icon_only_trigger_area_does_not_toggle_from_label_text() {
    let tree = sample_tree()
        .icons_visible(true)
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::IconOnly);

    let action = tree.hit_test(TreeViewHitTestInput {
        pointer_x: 64,
        pointer_y: 25,
        scroll_offset_y: 0,
    });

    assert_eq!(
        TreeViewAction::FocusNode {
            node_id: "src".to_string()
        },
        action
    );
}

#[test]
fn icon_only_trigger_area_toggles_from_disclosure_icon() {
    let tree = sample_tree()
        .icons_visible(true)
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::IconOnly);

    let action = tree.hit_test(TreeViewHitTestInput {
        pointer_x: 4,
        pointer_y: 25,
        scroll_offset_y: 0,
    });

    assert_eq!(
        TreeViewAction::ToggleNode {
            node_id: "src".to_string()
        },
        action
    );
}

#[test]
fn hit_metrics_unlabelled_rows_and_all_trigger_areas_are_explicit() {
    assert_hit_constants();
    assert_unlabelled_row_hits();
    assert_trigger_area_hits();
}

pub(super) fn sample_tree() -> TreeView {
    TreeView::new("Files")
        .item(TreeNode::new("src", "src", 0).directory())
        .item(TreeNode::new("src/lib.rs", "lib.rs", 1).file())
}
