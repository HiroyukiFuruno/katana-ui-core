use super::*;

#[path = "ui_tree_canvas_hit_text_alignment_tests.rs"]
mod alignment_tests;

#[path = "ui_tree_canvas_hit_fractional_bounds_tests.rs"]
mod fractional_bounds_tests;

#[path = "ui_tree_canvas_hit_wrapped_link_scroll_tests.rs"]
mod wrapped_link_scroll_tests;

#[path = "ui_tree_canvas_hit_wrapped_link_tests.rs"]
mod wrapped_link_tests;

#[test]
fn centered_link_text_action_rect_follows_rendered_text_alignment() {
    let root = UiNode::from(
        Text::new("docs")
            .text_role("html-centered")
            .text_spans(vec![UiTextSpan {
                text: "docs".to_string(),
                style: Default::default(),
                link_target: "https://example.test".to_string(),
            }]),
    );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert!(
        hits[0].rect.x > 80,
        "centered link hit rect must move with rendered text: {:?}",
        hits[0].rect
    );
}

#[test]
fn right_aligned_link_text_action_rect_follows_rendered_text_alignment() {
    let root =
        UiNode::from(
            Text::new("docs")
                .text_role("html-right")
                .text_spans(vec![UiTextSpan {
                    text: "docs".to_string(),
                    style: Default::default(),
                    link_target: "https://example.test".to_string(),
                }]),
        );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert!(
        hits[0].rect.x > 170,
        "right aligned link hit rect must move with rendered text: {:?}",
        hits[0].rect
    );
}

#[test]
fn link_text_action_rect_trims_inline_whitespace_like_underline_bounds() {
    let root = UiNode::from(Text::new("English | 日本語").text_spans(vec![
        UiTextSpan::plain("English |"),
        UiTextSpan {
            text: " 日本語 ".to_string(),
            style: Default::default(),
            link_target: "https://example.test/lang-ja".to_string(),
        },
    ]));
    let link_span_width = text_hit_width(&root, " 日本語 ");
    let leading_space_width = text_hit_width(&root, " ");
    let expected_x = 7 + text_hit_width(&root, "English |") + leading_space_width;
    let expected_width = link_span_width - leading_space_width - leading_space_width;

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 320,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert_eq!(
        UiTreeHitRect {
            x: expected_x,
            y: 11,
            width: expected_width,
            height: 20,
        },
        hits[0].rect
    );
}

#[path = "ui_tree_canvas_hit_text_tests/action_rect_collects.rs"]
mod action_rect_collects;
