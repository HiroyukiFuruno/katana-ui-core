use super::{TreeViewAction, TreeViewHitTestInput};

use crate::molecule::{TreeNode, TreeView};

fn assert_hit_constants() {
    assert_eq!(12, TreeView::indent_width());
    assert_eq!(16, TreeView::disclosure_width());
    assert_eq!(4, TreeView::disclosure_gap());
    assert_eq!(16, TreeView::icon_width());
    assert_eq!(6, TreeView::icon_gap());
}

fn assert_unlabelled_row_hits() {
    let unlabelled = TreeView::new("")
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::WholeElement)
        .item(TreeNode::new("root", "root", 0).directory());
    assert_eq!(1, unlabelled.row_count());
    assert_eq!(
        TreeViewAction::ToggleNode {
            node_id: "root".to_string(),
        },
        unlabelled.hit_test(TreeViewHitTestInput {
            pointer_x: u32::MAX,
            pointer_y: 0,
            scroll_offset_y: 0,
        })
    );
    assert_eq!(
        TreeViewAction::None,
        unlabelled.hit_test(TreeViewHitTestInput {
            pointer_x: 0,
            pointer_y: 100,
            scroll_offset_y: 0,
        })
    );
}

fn assert_trigger_area_hits() {
    assert_icon_hidden_hit();
    assert_icon_and_text_hit();
    assert_text_only_hits();
}

fn assert_icon_hidden_hit() {
    let icon_hidden = sample_tree()
        .icons_visible(false)
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::IconOnly);
    assert!(matches!(
        icon_hidden.hit_test(TreeViewHitTestInput {
            pointer_x: 1,
            pointer_y: 25,
            scroll_offset_y: 0,
        }),
        TreeViewAction::FocusNode { .. }
    ));
}

fn assert_icon_and_text_hit() {
    let icon_and_text =
        sample_tree().toggle_trigger_area(crate::molecule::DisclosureTriggerArea::IconAndText);
    assert!(matches!(
        icon_and_text.hit_test(TreeViewHitTestInput {
            pointer_x: 0,
            pointer_y: 25,
            scroll_offset_y: 0,
        }),
        TreeViewAction::ToggleNode { .. }
    ));
}

fn assert_text_only_hits() {
    let text_only = sample_tree()
        .icons_visible(true)
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::TextOnly);
    assert!(matches!(
        text_only.hit_test(TreeViewHitTestInput {
            pointer_x: 20,
            pointer_y: 25,
            scroll_offset_y: 0,
        }),
        TreeViewAction::FocusNode { .. }
    ));
    assert!(matches!(
        text_only.hit_test(TreeViewHitTestInput {
            pointer_x: 42,
            pointer_y: 25,
            scroll_offset_y: 0,
        }),
        TreeViewAction::ToggleNode { .. }
    ));

    let text_only_without_icons = sample_tree()
        .icons_visible(false)
        .toggle_trigger_area(crate::molecule::DisclosureTriggerArea::TextOnly);
    assert!(matches!(
        text_only_without_icons.hit_test(TreeViewHitTestInput {
            pointer_x: 1,
            pointer_y: 25,
            scroll_offset_y: 0,
        }),
        TreeViewAction::ToggleNode { .. }
    ));
}

#[path = "tests/hit_row_returns.rs"]
mod hit_row_returns;
use hit_row_returns::sample_tree;
