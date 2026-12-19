use super::*;

#[test]
fn deep_partial_text_scroll_renders_visible_lines_from_viewport_sized_canvas() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(220, 48, palette.background);
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 220,
            viewport_height: 48,
            offset_y: 4_800,
            content_height: 8_000,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Text, repeated_code_lines(420))
                .text(UiTextProps {
                    role: "code".to_string(),
                    line_height_px: SCROLL_TEST_ROW_HEIGHT,
                    wrap: UiTextWrapMode::NoWrap,
                    ..UiTextProps::default()
                })
                .height(UiDimension::Px(8_000)),
        );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 220,
            height: 48,
            scroll_y: 0.0,
        },
    );

    assert!(
        canvas.non_background_pixels(palette.background) > 100,
        "deep partial text scroll must still render visible code lines"
    );
}

#[test]
fn adjacent_scroll_areas_do_not_insert_implicit_gap() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        SCROLL_TEST_VIEWPORT_WIDTH,
        SCROLL_TEST_DOUBLE_ROW_HEIGHT,
        palette.background,
    );
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(scroll_area_with_child("code", "first"))
        .child(scroll_area_with_child("alert", "second"));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: SCROLL_TEST_VIEWPORT_WIDTH,
            height: SCROLL_TEST_DOUBLE_ROW_HEIGHT,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.code_background), pixel_at(&canvas, 4, 4));
    assert_eq!(
        Some(palette.alert_note_accent),
        pixel_at(&canvas, 2, 28),
        "the second scroll area must start immediately after the first viewport"
    );
}

pub(super) fn scroll_area_with_child(role: &str, label: &str) -> UiNode {
    UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: SCROLL_TEST_VIEWPORT_WIDTH as u32,
            viewport_height: u32::from(SCROLL_TEST_ROW_HEIGHT),
            content_height: u32::from(SCROLL_TEST_ROW_HEIGHT),
            ..UiScrollAreaProps::default()
        })
        .child(role_text(role, label))
}

pub(super) fn repeated_code_lines(count: usize) -> String {
    (0..count)
        .map(|index| format!("let value_{index} = {index};"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn count_pixel(canvas: &Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(super) fn max_horizontal_color_run(canvas: &Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .chunks(canvas.width())
        .map(|row| {
            row.iter()
                .fold((0usize, 0usize), |(longest, current), pixel| {
                    if *pixel == color {
                        let current = current.saturating_add(1);
                        (longest.max(current), current)
                    } else {
                        (longest, 0)
                    }
                })
                .0
        })
        .max()
        .unwrap_or_default()
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}
