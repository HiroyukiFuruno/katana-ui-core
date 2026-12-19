use super::*;

#[test]
fn code_trailing_spaces_are_not_duplicated_after_narrow_soft_wraps() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());

    for expected in ["word  \nbeta", "word  "] {
        let root: UiNode = Text::new(expected)
            .text_role("code")
            .wrap(UiTextWrapMode::Wrap)
            .into();
        for width in [1, 8] {
            let area = UiTreeRenderArea {
                x: 0,
                y: 0,
                width,
                height: 1_200,
                scroll_y: 0.0,
            };
            let mut canvas = Canvas::new(width, area.height, 0);
            renderer.render(&mut canvas, &root, area);

            assert_eq!(
                Some(expected.to_owned()),
                canvas.copy_text_in_selection(Some((0, 0)), Some((width, area.height))),
                "preserved trailing spaces must stay exact at width {width}"
            );
        }
    }
}

#[test]
fn rich_soft_wrap_preserves_spaces_from_prior_spans_before_explicit_separators() {
    let word = "pneumonoultramicroscopicsilicovolcanoconiosis";
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    for separator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        let expected = format!("{word} {separator}beta");
        let root = rich_wrapped_node(
            &expected,
            vec![
                bold_span(word),
                UiTextSpan::plain(" "),
                UiTextSpan::plain(separator),
                UiTextSpan::plain("beta"),
            ],
        );
        assert_copy_contract(&renderer, &root, &expected);
    }

    let expected = format!("{word} \r\nbeta");
    let root = rich_wrapped_node(
        &expected,
        vec![
            bold_span(word),
            UiTextSpan::plain(" "),
            UiTextSpan::plain("\r"),
            UiTextSpan::plain("\n"),
            UiTextSpan::plain("beta"),
        ],
    );
    assert_copy_contract(&renderer, &root, &expected);
}

pub(super) fn assert_split_whitespace_copy(
    renderer: &UiTreeCanvasRenderer,
    plain_word: &str,
    rich_word: &str,
    width: usize,
) {
    for count in SPACE_SPAN_COUNTS {
        for separator in std::iter::once("").chain(SOURCE_SEPARATORS) {
            let spaces = " ".repeat(count);
            let plain_expected = format!("{plain_word}{spaces}{separator}beta");
            let plain_root: UiNode = Text::new(&plain_expected)
                .text_role("markdown-paragraph")
                .wrap(UiTextWrapMode::Wrap)
                .into();
            let rich_expected = format!("{rich_word}{spaces}{separator}beta");
            let rich_root = rich_wrapped_node(
                &rich_expected,
                split_whitespace_spans(rich_word, count, separator),
            );
            if separator.is_empty() && count == 1 {
                assert_canvas_copy(renderer, &plain_root, &plain_expected, width);
            }
            assert_canvas_copy(renderer, &rich_root, &rich_expected, width);
        }
    }
}

pub(super) fn split_whitespace_spans(word: &str, count: usize, separator: &str) -> Vec<UiTextSpan> {
    let mut spans = vec![bold_span(word)];
    spans.extend((0..count).map(|_| UiTextSpan {
        text: " ".to_owned(),
        style: UiTextSpanStyle {
            italic: true,
            ..UiTextSpanStyle::default()
        },
        link_target: String::new(),
    }));
    append_separator_spans(&mut spans, separator);
    spans.push(UiTextSpan::plain("beta"));
    spans
}

pub(super) fn rich_wrapped_node(label: &str, spans: Vec<UiTextSpan>) -> UiNode {
    Text::new(label)
        .text_role("markdown-paragraph")
        .wrap(UiTextWrapMode::Wrap)
        .text_spans(spans)
        .into()
}

pub(super) fn assert_canvas_copy(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    expected: &str,
    width: usize,
) {
    let text_kind = if root.props().text.spans.is_empty() {
        "plain"
    } else {
        "rich"
    };
    for _ in 0..2 {
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width,
            height: COPY_TEST_HEIGHT,
            scroll_y: 0.0,
        };
        let mut canvas = Canvas::new(width, area.height, 0);
        renderer.render(&mut canvas, root, area);
        assert!(
            canvas
                .text_runs()
                .first()
                .zip(canvas.text_runs().last())
                .is_some_and(|(first, last)| first.y() < last.y()),
            "the source must cross a rendered line boundary: {expected:?} at width {width}"
        );

        assert_eq!(
            Some(expected.to_owned()),
            canvas.copy_text_in_selection(Some((0, 0)), Some((width, area.height))),
            "split source whitespace must survive for {text_kind} text at width {width} from {expected:?}"
        );
    }
}
