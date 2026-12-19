use super::*;

#[test]
fn document_accordion_labels_keep_fractional_origins_until_scaled_paint() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    for role in ["html-accordion", "html-accordion-preview"] {
        assert_document_accordion_role(&renderer, palette, role);
    }
}

pub(super) fn assert_document_accordion_role(
    renderer: &UiTreeCanvasRenderer,
    palette: UiTreeCanvasPalette,
    role: &str,
) {
    let node = UiNode::new(UiNodeKind::Accordion, "Document").text(UiTextProps {
        role: role.to_owned(),
        ..UiTextProps::default()
    });
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: ACCORDION_CANVAS_WIDTH,
        height: ACCORDION_CANVAS_HEIGHT,
        scroll_y: 0.0,
    };
    let mut integral_canvas = Canvas::new_scaled(
        ACCORDION_CANVAS_WIDTH,
        ACCORDION_CANVAS_HEIGHT,
        ACCORDION_SCALE,
        palette.background,
    );
    let mut integral_y = INTEGRAL_ACCORDION_Y;
    renderer.draw_accordion_with_logical_cursor(
        &mut integral_canvas,
        &node,
        0,
        &mut integral_y,
        area,
        palette,
    );
    let mut fractional_canvas = Canvas::new_scaled(
        ACCORDION_CANVAS_WIDTH,
        ACCORDION_CANVAS_HEIGHT,
        ACCORDION_SCALE,
        palette.background,
    );
    let mut fractional_y = FRACTIONAL_ACCORDION_Y;
    renderer.draw_accordion_with_logical_cursor(
        &mut fractional_canvas,
        &node,
        0,
        &mut fractional_y,
        area,
        palette,
    );
    assert_eq!(
        first_non_background_row(&integral_canvas, palette.background) + 1,
        first_non_background_row(&fractional_canvas, palette.background),
        "{role} label must retain its half-pixel logical origin at scale 2"
    );
}

#[test]
fn ordinary_accordion_labels_keep_fractional_origins_until_scaled_paint() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let node = UiNode::new(UiNodeKind::Accordion, "Storybook");
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 120,
        scroll_y: 0.0,
    };

    let mut integral_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut integral_y = 31.0;
    renderer.draw_accordion_with_logical_cursor(
        &mut integral_canvas,
        &node,
        0,
        &mut integral_y,
        area,
        palette,
    );
    let integral_top = first_non_background_row(&integral_canvas, palette.background);

    let mut fractional_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut fractional_y = 31.5;
    renderer.draw_accordion_with_logical_cursor(
        &mut fractional_canvas,
        &node,
        0,
        &mut fractional_y,
        area,
        palette,
    );
    let fractional_top = first_non_background_row(&fractional_canvas, palette.background);

    assert_eq!(integral_top + 1, fractional_top);
}

#[test]
fn container_chrome_keeps_fractional_origin_until_scaled_paint() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let node = UiNode::new(UiNodeKind::Card, "Card")
        .height(UiDimension::px(CONTAINER_CONTENT_HEIGHT))
        .visual_role(UiVisualRole::HoverSurface);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: CONTAINER_CANVAS_WIDTH,
        height: CONTAINER_CANVAS_HEIGHT,
        scroll_y: 0.0,
    };
    let integral_canvas =
        render_container_at(&renderer, &node, area, palette, INTEGRAL_ACCORDION_Y);
    let fractional_canvas =
        render_container_at(&renderer, &node, area, palette, FRACTIONAL_ACCORDION_Y);

    assert_ne!(
        palette.background,
        integral_canvas.pixels()
            [INTEGRAL_CONTAINER_ROW * integral_canvas.width() + CONTAINER_SAMPLE_X],
        "the integral container hover surface starts on physical row 62"
    );
    assert_eq!(
        palette.background,
        fractional_canvas.pixels()
            [INTEGRAL_CONTAINER_ROW * fractional_canvas.width() + CONTAINER_SAMPLE_X],
        "a 31.5px container origin must not paint chrome on physical row 62"
    );
    assert_ne!(
        palette.background,
        fractional_canvas.pixels()
            [FRACTIONAL_CONTAINER_ROW * fractional_canvas.width() + CONTAINER_SAMPLE_X],
        "a 31.5px container origin must paint chrome on physical row 63"
    );
}

pub(super) fn first_non_background_row(canvas: &Canvas, background: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .position(|pixel| *pixel != background)
        .map(|index| index / canvas.width())
        .expect("accordion label is drawn")
}
