use super::*;

#[test]
fn closed_document_accordion_uses_fractional_line_box_height_before_visibility() {
    let typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5));
    let renderer =
        UiTreeCanvasRenderer::with_document_typography(ThemeSnapshot::dark(), typography);
    let node = UiNode::from(crate::molecule::Accordion::new("closed")).text(UiTextProps {
        role: "body".to_owned(),
        ..UiTextProps::default()
    });
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 40,
        scroll_y: 0.0,
    };
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    assert_eq!(
        31.5,
        super::super::logical_node_height(
            &renderer,
            renderer.text_context(palette),
            &node,
            0,
            area
        )
    );
}

#[test]
fn incremental_scroll_container_reserves_its_explicit_height_after_short_children() {
    let theme = ThemeSnapshot::dark();
    let renderer = UiTreeCanvasRenderer::new(theme.clone());
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 120,
        height: 24,
        scroll_y: 0.0,
    };
    let node = UiNode::new(UiNodeKind::Column, "")
        .height(UiDimension::Px(60))
        .child(UiNode::new(UiNodeKind::Text, "short"));
    let mut canvas = Canvas::new(area.width, area.height, palette.background);
    let mut logical_y = 0.0;
    let mut render_y = 0.0;
    let mut context = ScrollDrawContext {
        renderer: &renderer,
        canvas: &mut canvas,
        source_y: 0.0,
        area,
        palette,
        text_context: renderer.text_context(palette),
    };

    draw_visible_node(&mut context, &node, 0, &mut logical_y, &mut render_y);

    assert_eq!(60.0, logical_y);
}

#[test]
fn scroll_area_renders_direct_grids_and_reserves_each_grid_height() {
    let theme = ThemeSnapshot::dark();
    let renderer = UiTreeCanvasRenderer::new(theme.clone());
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 24,
        height: 32,
        scroll_y: 0.0,
    };
    let node = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 24,
            viewport_height: 32,
            content_width: 24,
            content_height: 32,
            ..UiScrollAreaProps::default()
        })
        .child(colored_grid("#AA0000"))
        .child(colored_grid("#00AA00"));
    let mut canvas = Canvas::new(area.width, area.height, palette.background);
    let mut y = 0;

    draw_scroll_area(&renderer, &mut canvas, &node, 0, &mut y, area, palette);

    assert_eq!(32, y);
    let first_grid_pixel = pixel_at(&canvas, 1, 1);
    let second_grid_pixel = pixel_at(&canvas, 1, 17);
    assert_ne!(palette.background, first_grid_pixel);
    assert_ne!(palette.background, second_grid_pixel);
    assert_ne!(first_grid_pixel, second_grid_pixel);
}

#[test]
fn scroll_area_keeps_fractional_text_cursor_between_direct_children() {
    let theme = ThemeSnapshot::dark();
    let typography = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5));
    let renderer = UiTreeCanvasRenderer::with_document_typography(theme.clone(), typography);
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 160,
        height: 80,
        scroll_y: 0.0,
    };
    let node = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 160,
            viewport_height: 80,
            content_width: 160,
            content_height: 80,
            ..UiScrollAreaProps::default()
        })
        .child(highlighted_text_node("first"))
        .child(highlighted_text_node("second"));
    let mut canvas = Canvas::new_scaled(160, 80, 2.0, palette.background);
    let mut y = 0;

    draw_scroll_area(&renderer, &mut canvas, &node, 0, &mut y, area, palette);

    assert_fractional_direct_children(&renderer, &mut canvas, &node, area, palette);
}

#[test]
fn partial_scroll_offset_keeps_fractional_logical_coordinate() {
    let node_top = 31.5;
    let source_y = 32.0;

    assert_eq!(0.5, partial_scroll_source_offset(source_y, node_top));
}

pub(super) fn colored_grid(fill_color: &str) -> UiNode {
    UiNode::new(UiNodeKind::Grid, "").grid(UiGridProps {
        total_width: 24,
        total_height: 16,
        viewport: UiGridViewport::new(24, 16),
        show_grid_lines: false,
        cells: vec![UiGridCell {
            bounds: UiRect::new(0, 0, 24, 16),
            clipped_bounds: UiRect::new(0, 0, 24, 16),
            appearance: UiGridCellAppearance {
                fill_color: Some(fill_color.to_owned()),
                ..UiGridCellAppearance::default()
            },
            ..UiGridCell::default()
        }],
        ..UiGridProps::default()
    })
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> u32 {
    canvas.pixels()[y * canvas.width() + x]
}
