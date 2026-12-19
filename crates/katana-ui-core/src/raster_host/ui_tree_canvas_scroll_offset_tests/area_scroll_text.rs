use super::*;

#[test]
fn scroll_area_offset_moves_rendered_content() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        SCROLL_TEST_VIEWPORT_WIDTH,
        SCROLL_TEST_PRIMARY_VIEWPORT_HEIGHT,
        palette.background,
    );
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: SCROLL_TEST_VIEWPORT_WIDTH as u32,
            viewport_height: SCROLL_TEST_PRIMARY_VIEWPORT_HEIGHT as u32,
            offset_y: SCROLL_TEST_ROW_OFFSET_Y,
            content_height: SCROLL_TEST_THREE_ROW_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(role_text("alert", "first"))
                .child(role_text("code", "second")),
        );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: SCROLL_TEST_VIEWPORT_WIDTH,
            height: SCROLL_TEST_PRIMARY_VIEWPORT_HEIGHT,
            scroll_y: 0.0,
        },
    );

    let code_pixels = count_pixel(&canvas, palette.code_background);
    let alert_pixels = count_pixel(&canvas, palette.alert_note_accent);

    assert!(code_pixels > 100);
    assert!(
        code_pixels > alert_pixels,
        "scroll offset should expose the second row more than the first row: code={code_pixels} alert={alert_pixels}"
    );
}

#[test]
fn scroll_area_preserves_column_gap_in_virtualized_offsets() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(
        SCROLL_TEST_VIEWPORT_WIDTH,
        SCROLL_TEST_GAP_VIEWPORT_HEIGHT,
        palette.background,
    );
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: SCROLL_TEST_VIEWPORT_WIDTH as u32,
            viewport_height: SCROLL_TEST_GAP_VIEWPORT_HEIGHT as u32,
            offset_y: SCROLL_TEST_ROW_OFFSET_Y,
            content_height: SCROLL_TEST_GAP_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(UiNode::from(
            Column::new()
                .gap(Length::px(SCROLL_TEST_GAP_HEIGHT))
                .child(role_text("code", "first"))
                .child(role_text("alert", "second")),
        ));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: SCROLL_TEST_VIEWPORT_WIDTH,
            height: SCROLL_TEST_GAP_VIEWPORT_HEIGHT,
            scroll_y: 0.0,
        },
    );

    assert_eq!(
        0,
        canvas.non_background_pixels(palette.background),
        "row-height offset must show the column gap, not the next row"
    );
}

#[test]
fn scroll_area_measures_wrapped_text_with_rendered_line_count() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(160, 36, palette.background);
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 160,
            viewport_height: 36,
            offset_y: 30,
            content_height: 160,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(intrinsic_role_text(
                    "alert",
                    "first first first first first first first first first",
                ))
                .child(intrinsic_role_text("code", "second")),
        );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 160,
            height: 36,
            scroll_y: 0.0,
        },
    );

    let code_background_run = max_horizontal_color_run(&canvas, palette.code_background);
    let visible_pixels = canvas.non_background_pixels(palette.background);

    assert!(
        code_background_run <= 1,
        "scrolled code row must stay outside the viewport: code_background_run={code_background_run}"
    );
    assert!(
        visible_pixels > 100,
        "wrapped first text must still occupy the scrolled viewport: visible={visible_pixels}"
    );
}

pub(super) fn role_text(role: &str, label: &str) -> UiNode {
    UiNode::new(UiNodeKind::Text, label)
        .text(UiTextProps {
            role: role.to_string(),
            line_height_px: SCROLL_TEST_ROW_HEIGHT,
            ..UiTextProps::default()
        })
        .height(UiDimension::Px(SCROLL_TEST_ROW_HEIGHT))
}

pub(super) fn intrinsic_role_text(role: &str, label: &str) -> UiNode {
    UiNode::new(UiNodeKind::Text, label).text(UiTextProps {
        role: role.to_string(),
        wrap: UiTextWrapMode::Wrap,
        ..UiTextProps::default()
    })
}
