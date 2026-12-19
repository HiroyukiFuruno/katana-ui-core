use super::*;

#[test]
fn table_text_role_draws_cells_across_columns() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(1280, 160, palette.background);
    let root = text_table_node(
        "Feature | Status\nHTML alignment | covered",
        UiDimension::Px(0),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 160,
            scroll_y: 0.0,
        },
    );

    assert!(text_pixels_after_x(&canvas, palette.text, 650) > 10);
}

#[test]
fn table_text_role_draws_row_grid_and_backgrounds() {
    let theme = theme_with_table_tokens();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(420, 180, palette.background);
    let root = text_table_node(
        "Feature | Status\nHeader | Active\nAnother row | Completed",
        UiDimension::Px(0),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 420,
            height: 180,
            scroll_y: 0.0,
        },
    );

    assert!(count_pixel(&canvas, palette.muted_border) > 80);

    let row0 = pixel_at(&canvas, 390, 20).kuc_expect("row background should exist");
    let row1 = pixel_at(&canvas, 390, 80).kuc_expect("row background should exist");
    let row2 = pixel_at(&canvas, 390, 140).kuc_expect("row background should exist");

    assert_eq!(TABLE_HEADER_BACKGROUND, row0);
    assert_eq!(TABLE_ROW_BACKGROUND, row1);
    assert_eq!(TABLE_EVEN_ROW_BACKGROUND, row2);
}

#[test]
fn table_text_role_uses_separator_alignment() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(900, 140, palette.background);
    let root = text_table_node(
        "| Left | Center | Right |\n| :--- | :---: | ---: |\n| A | B | C |",
        UiDimension::Px(0),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 900,
            height: 140,
            scroll_y: 0.0,
        },
    );

    assert!(text_pixels_between_x(&canvas, palette.text, 16, 80) > 0);
    assert!(text_pixels_between_x(&canvas, palette.text, 430, 480) > 0);
    assert!(text_pixels_between_x(&canvas, palette.text, 850, 890) > 0);
}

#[test]
fn table_text_role_wraps_long_cell_content_and_increases_height() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(320, 220, palette.background);
    let root = text_table_node(
        "Feature | Status\nA very long status string that should wrap across multiple wrapped lines | Completed",
        UiDimension::Px(0),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 320,
            height: 220,
            scroll_y: 0.0,
        },
    );

    assert!(count_pixel(&canvas, palette.muted_border) > 80);
    let rows = rows_with_color(&canvas, palette.text);
    assert!(
        !rows.is_empty(),
        "wrapped table text should draw rows with text pixels"
    );
    let Some(first_row) = rows.first() else {
        return;
    };
    let Some(last_row) = rows.last() else {
        return;
    };
    assert!(last_row.saturating_sub(*first_row) >= 60);
}

pub(super) fn text_table_node(label: &str, height: UiDimension) -> UiNode {
    UiNode::new(UiNodeKind::Text, label)
        .text(UiTextProps {
            role: "table".to_string(),
            ..UiTextProps::default()
        })
        .height(height)
}

pub(super) fn theme_with_table_tokens() -> ThemeSnapshot {
    let mut theme = ThemeSnapshot::light();
    theme.colors.extend([
        color_token("table-row-background", TABLE_ROW_BACKGROUND),
        color_token("table-header-background", TABLE_HEADER_BACKGROUND),
        color_token("table-even-row-background", TABLE_EVEN_ROW_BACKGROUND),
        color_token("border", TABLE_BORDER),
    ]);
    theme
}

pub(super) fn text_pixels_after_x(canvas: &Canvas, color: u32, minimum_x: usize) -> usize {
    canvas
        .pixels()
        .iter()
        .enumerate()
        .filter(|(index, pixel)| **pixel == color && index % canvas.width() >= minimum_x)
        .count()
}

pub(super) fn count_pixel(canvas: &Canvas, expected: u32) -> usize {
    canvas.pixels().iter().filter(|it| **it == expected).count()
}
