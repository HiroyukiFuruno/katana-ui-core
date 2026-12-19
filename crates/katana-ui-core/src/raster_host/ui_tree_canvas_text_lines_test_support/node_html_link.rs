use super::*;

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn html_span_node(
    label: &str,
    role: &str,
) -> UiNode {
    Text::new(label)
        .text_role(role)
        .text_spans(vec![UiTextSpan {
            text: label.to_string(),
            style: Default::default(),
            link_target: String::new(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn emoji_node() -> UiNode {
    Text::new("🔥")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "🔥".to_string(),
            style: UiTextSpanStyle::default().emoji(),
            link_target: String::new(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn whitespace_strike_node() -> UiNode {
    Text::new("          ")
        .font_role("code")
        .text_role("code")
        .text_spans(vec![UiTextSpan {
            text: "          ".to_string(),
            style: UiTextSpanStyle {
                strikethrough: true,
                color_rgba: [0xcc, 0x66, 0x33, 0xff],
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn underline_node() -> UiNode {
    Text::new("Underline")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "Underline".to_string(),
            style: UiTextSpanStyle {
                underline: true,
                ..UiTextSpanStyle::default()
            },
            link_target: "https://example.com".to_string(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn padded_link_node() -> UiNode {
    Text::new("English  日本語 ")
        .text_role("body")
        .text_spans(vec![
            UiTextSpan::plain("English"),
            UiTextSpan {
                text: " 日本語 ".to_string(),
                style: UiTextSpanStyle::default(),
                link_target: "#lang-ja".to_string(),
            },
        ])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn html_right_link_node() -> UiNode {
    Text::new("Right aligned link")
        .text_role("html-right")
        .text_spans(vec![UiTextSpan {
            text: "Right aligned link".to_string(),
            style: UiTextSpanStyle::default(),
            link_target: "https://example.com/kdv".to_string(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn html_padded_link_node() -> UiNode {
    Text::new("日本語  ")
        .text_role("html-left")
        .text_spans(vec![UiTextSpan {
            text: "日本語  ".to_string(),
            style: UiTextSpanStyle::default(),
            link_target: "https://example.com/kdv".to_string(),
        }])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn split_space_node() -> UiNode {
    Text::new("H1 Heading")
        .text_role("heading")
        .text_spans(vec![
            UiTextSpan::plain("H1"),
            UiTextSpan::plain(" "),
            UiTextSpan::plain("Heading"),
        ])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn single_space_node() -> UiNode {
    Text::new("H1 Heading")
        .text_role("heading")
        .text_spans(vec![UiTextSpan::plain("H1 Heading")])
        .into()
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn horizontal_ink_bounds(
    canvas: &Canvas,
) -> Option<(usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        if *pixel == TEST_BACKGROUND {
            continue;
        }
        let x = index % canvas.width();
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    (min_x <= max_x).then_some((min_x, max_x))
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn horizontal_non_background_bounds(
    canvas: &Canvas,
    background: u32,
) -> Option<(usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        if *pixel == background {
            continue;
        }
        let x = index % canvas.width();
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    (min_x <= max_x).then_some((min_x, max_x))
}

pub(in crate::raster_host::ui_tree_canvas_text::text_lines) fn column_has_ink(
    canvas: &Canvas,
    x: usize,
    background: u32,
) -> bool {
    (0..canvas.height()).any(|y| canvas.pixels()[y * canvas.width() + x] != background)
}
