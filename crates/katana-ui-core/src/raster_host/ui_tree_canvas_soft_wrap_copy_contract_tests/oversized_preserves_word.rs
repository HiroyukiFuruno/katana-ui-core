use super::*;

#[test]
fn oversized_plain_word_preserves_following_source_space_on_cold_and_warm_wraps() {
    let expected = format!("{OVERSIZED_WORD} beta");
    let root: UiNode = Text::new(&expected)
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .into();

    assert_oversized_prose_copy_contract(&root, &expected);
}

#[test]
fn oversized_rich_word_preserves_following_source_space_on_cold_and_warm_wraps() {
    let expected = format!("{OVERSIZED_WORD} beta");
    let root: UiNode = Text::new(&expected)
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .text_spans(vec![
            UiTextSpan {
                text: OVERSIZED_WORD.to_owned(),
                style: UiTextSpanStyle {
                    bold: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
            UiTextSpan {
                text: " beta".to_owned(),
                style: UiTextSpanStyle {
                    italic: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ])
        .into();

    assert_oversized_prose_copy_contract(&root, &expected);
}

#[test]
fn oversized_rich_word_preserves_space_in_a_whitespace_only_style_span() {
    let expected = format!("{OVERSIZED_WORD}  beta");
    let root: UiNode = Text::new(&expected)
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .text_spans(vec![
            UiTextSpan {
                text: OVERSIZED_WORD.to_owned(),
                style: UiTextSpanStyle {
                    bold: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
            UiTextSpan::plain(" "),
            UiTextSpan::plain(" "),
            UiTextSpan {
                text: "beta".to_owned(),
                style: UiTextSpanStyle {
                    italic: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: String::new(),
            },
        ])
        .into();

    assert_oversized_prose_copy_contract(&root, &expected);
}

#[test]
fn oversized_word_preserves_explicit_paragraph_separators() {
    for separator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        for source_space in ["", " "] {
            let expected = format!("{OVERSIZED_WORD}{source_space}{separator}beta");
            let root: UiNode = Text::new(&expected)
                .text_role("markdown-paragraph")
                .wrap(UiTextWrapMode::Wrap)
                .into();

            assert_oversized_prose_copy_contract(&root, &expected);
        }
    }
}

#[test]
fn oversized_rich_word_preserves_space_before_explicit_separators() {
    for separator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        let expected = format!("{OVERSIZED_WORD} {separator}beta");
        let root: UiNode = Text::new(&expected)
            .text_role("markdown-paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![
                UiTextSpan {
                    text: OVERSIZED_WORD.to_owned(),
                    style: UiTextSpanStyle {
                        bold: true,
                        ..UiTextSpanStyle::default()
                    },
                    link_target: String::new(),
                },
                UiTextSpan::plain(format!(" {separator}")),
                UiTextSpan {
                    text: "beta".to_owned(),
                    style: UiTextSpanStyle {
                        italic: true,
                        ..UiTextSpanStyle::default()
                    },
                    link_target: String::new(),
                },
            ])
            .into();

        assert_oversized_prose_copy_contract(&root, &expected);
    }
}

#[test]
fn soft_wrapped_code_copy_does_not_add_visual_line_separators() {
    let renderer = code_renderer();
    let root = wrapped_code_node();

    for width in [24, 48, 120] {
        assert_soft_wrapped_copy(&renderer, &root, width);
    }
}

pub(super) fn assert_oversized_prose_copy_contract(root: &UiNode, expected: &str) {
    assert!(!preserves_whitespace(root));
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for &width in OVERSIZED_PROSE_WIDTHS {
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width,
            height: COPY_AREA_HEIGHT,
            scroll_y: 0.0,
        };
        for _ in 0..2 {
            let mut canvas = Canvas::new(width, area.height, 0);
            renderer.render(&mut canvas, root, area);
            assert!(
                canvas.text_runs().len() > 3,
                "oversized word must chunk and wrap at width {width}"
            );
            assert_eq!(
                Some(expected.to_owned()),
                canvas.copy_text_in_selection(Some((0, 0)), Some((width, area.height))),
                "source separators after an oversized word must survive at width {width}"
            );
        }
    }
}
