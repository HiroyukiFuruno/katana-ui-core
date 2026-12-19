use super::*;

use crate::raster_host::ui_tree_canvas_types::UiTreeHostActionHit;

use crate::test_assert::KucTestExpect;

use katana_ui_core::render_model::{UiTextSpan, UiTextWrapMode};

const LINK_TEXT: &str = "documentationdocumentationdocumentation";

const LINK_TARGET: &str = "https://example.test/documentation";

const FIRST_LABEL: &str = "Foo";

const SECOND_LABEL: &str = "Bar";

const JAPANESE_LABEL: &str = "日本";

const SECOND_LINK_TARGET: &str = "https://example.test/japanese";

const AREA_X: usize = 7;

const AREA_Y: usize = 11;

const AREA_WIDTH: usize = 120;

const LINE_HEIGHT: usize = 34;

const LINK_GRAPHEME_COUNT: usize = 39;

const COMPLETE_AREA_HEIGHT: usize = LINE_HEIGHT * LINK_GRAPHEME_COUNT;

#[test]
fn normalized_leading_whitespace_does_not_shift_the_next_same_url_link_action() {
    let first_source_label = " Foo";
    let root = UiNode::from(
        Text::new(" Foo\nBar")
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![
                link_span(first_source_label),
                UiTextSpan::plain("\n"),
                link_span(SECOND_LABEL),
            ]),
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: LINE_HEIGHT,
        scroll_y: LINE_HEIGHT as f32,
    };
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());

    let visible_hits = renderer.host_action_hit_rects(&root, area);
    let document_hits = renderer.document_host_action_hit_rects(&root, area);

    assert_eq!(vec![SECOND_LABEL], action_labels(&visible_hits));
    assert_eq!(
        vec![first_source_label, SECOND_LABEL],
        action_labels(&document_hits)
    );
}

#[test]
fn code_no_wrap_line_break_keeps_the_following_link_source_action() {
    assert_eq!(
        JAPANESE_LABEL,
        following_code_link_label(UiTextWrapMode::NoWrap)
    );
}

#[test]
fn code_wrapped_line_break_keeps_the_following_link_source_action() {
    assert_eq!(
        JAPANESE_LABEL,
        following_code_link_label(UiTextWrapMode::Wrap)
    );
}

fn link_span(label: &str) -> UiTextSpan {
    UiTextSpan {
        text: label.to_owned(),
        style: Default::default(),
        link_target: LINK_TARGET.to_owned(),
    }
}

fn action_labels(hits: &[UiTreeHostActionHit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.action.label.as_str()).collect()
}

fn following_code_link_label(wrap: UiTextWrapMode) -> String {
    let root = UiNode::from(
        Text::new("Foo \nBar日本")
            .text_role("code")
            .wrap(wrap)
            .text_spans(vec![
                link_span("Foo \nBar"),
                UiTextSpan {
                    text: JAPANESE_LABEL.to_owned(),
                    style: Default::default(),
                    link_target: SECOND_LINK_TARGET.to_owned(),
                },
            ]),
    );
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    renderer
        .document_host_action_hit_rects(
            &root,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: AREA_WIDTH,
                height: COMPLETE_AREA_HEIGHT,
                scroll_y: 0.0,
            },
        )
        .into_iter()
        .find(|hit| hit.action.payload == SECOND_LINK_TARGET)
        .kuc_expect("following Japanese link hit")
        .action
        .label
}

#[path = "ui_tree_canvas_hit_wrapped_link_scroll_tests/link_scrolled_hit.rs"]
mod link_scrolled_hit;
