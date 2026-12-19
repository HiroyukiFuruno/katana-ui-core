use super::*;

#[test]
fn quoted_list_item_draws_material_bullet_and_offsets_text() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(260, 80, palette.background);
    let root = UiNode::new(UiNodeKind::Text, "List item 1")
        .text(UiTextProps {
            role: "blockquote".to_string(),
            ..UiTextProps::default()
        })
        .common(quote_bullet_common(1))
        .height(UiDimension::Px(46));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 204,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.muted_border), pixel_at(&canvas, 56, 8));
    assert!(count_pixel(&canvas, palette.text) > 0);
    assert_eq!(Some(palette.background), pixel_at(&canvas, 84, 17));
}

#[test]
fn list_marker_bullet_uses_text_color_material_dot() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(120, 60, palette.background);
    let root = UiNode::new(UiNodeKind::Text, "  ")
        .text(UiTextProps {
            role: "list-marker".to_string(),
            ..UiTextProps::default()
        })
        .height(UiDimension::Px(46));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 64,
            height: 60,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.text), pixel_at(&canvas, 70, 17));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 56, 6));
}

#[test]
fn list_marker_center_matches_list_item_text_ink_center() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(260, 60, palette.background);
    let marker = UiNode::from(Text::new("  ").text_role("list-marker"))
        .width(UiDimension::Px(44))
        .height(UiDimension::Px(46));
    let body = UiNode::from(Text::new("List item").text_role("list-item"))
        .width(UiDimension::Px(160))
        .height(UiDimension::Px(46));
    let root = UiNode::from(Row::new().child(marker).child(body));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 204,
            height: 60,
            scroll_y: 0.0,
        },
    );

    let marker_bounds = vertical_bounds_for_color_in_x_range(&canvas, palette.text, 64, 82)
        .kuc_expect("list marker should draw text-color pixels");
    let text_bounds = vertical_bounds_for_color_in_x_range(&canvas, palette.text, 100, 220)
        .kuc_expect("list item body should draw text-color pixels");

    assert!(
        marker_bounds
            .center_twice()
            .abs_diff(text_bounds.center_twice())
            <= 4,
        "list marker center must align with body text ink: marker={marker_bounds:?}, text={text_bounds:?}"
    );
}

#[test]
fn ordered_list_marker_renders_text_without_selection_square() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(140, 60, palette.background);
    let root = UiNode::new(UiNodeKind::Text, "1.")
        .text(UiTextProps {
            role: "list-marker".to_string(),
            ..UiTextProps::default()
        })
        .height(UiDimension::Px(46));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 56,
            y: 0,
            width: 84,
            height: 60,
            scroll_y: 0.0,
        },
    );

    assert_eq!(0, count_pixel(&canvas, palette.selection));
    assert!(count_pixel(&canvas, palette.text) > 0);
}

#[test]
fn layout_container_does_not_shift_markdown_body_text() {
    let direct = render_canvas(UiNode::new(UiNodeKind::Text, "Body"));
    let column = render_canvas(
        UiNode::new(UiNodeKind::Column, "").child(UiNode::new(UiNodeKind::Text, "Body")),
    );

    assert_eq!(
        first_content_x(&direct),
        first_content_x(&column),
        "layout-only nodes must not add visual indentation"
    );
}
