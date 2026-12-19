use super::*;

#[test]
fn body_text_wraps_to_second_visual_line() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(120, 120, palette.background);
    let tree = UiTree::new(
        Text::new("This is a very long line that must wrap")
            .text_role("body")
            .wrap(UiTextWrapMode::Wrap),
    );

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert!(range_has_content(&canvas, palette.background, 40, 92));
}

#[test]
fn container_width_constrains_child_text_wrap_area() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(800, 140, palette.background);
    let root: UiNode = Column::new()
        .child(
            Text::new("This document body line wraps when container width is enforced.")
                .wrap(UiTextWrapMode::Wrap),
        )
        .into();
    let tree = UiTree::new(root.width(UiDimension::Px(180)));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 800,
            height: 140,
            scroll_y: 0.0,
        },
    );

    assert!(range_has_content(&canvas, palette.background, 40, 92));
}

#[test]
fn hover_surface_for_wrapped_text_uses_measured_child_height() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(160, 96, palette.background);
    let text: UiNode = Text::new("Hover surface wraps long document text onto multiple rows.")
        .wrap(UiTextWrapMode::Wrap)
        .into();
    let tree = UiTree::new(text.stable_node_id("target"))
        .with_hover_surface_for_node_id(Some(&"target".into()));

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 160,
            height: 96,
            scroll_y: 0.0,
        },
    );

    let highlighted = pixel_at(&canvas, 4, 36);
    assert_ne!(Some(palette.background), highlighted);
    assert_ne!(Some(palette.hover_background), highlighted);
}

#[test]
fn clipped_tree_hover_surface_only_changes_visible_hit_pixels() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let root = scrolled_hover_target_tree(false);
    let hovered_root = scrolled_hover_target_tree(true);
    let mut normal = Canvas::new(180, 80, palette.background);
    let mut hovered = Canvas::new(180, 80, palette.background);

    UiTreeCanvasRenderer::new(theme.clone()).render(&mut normal, root.root(), render_area(180, 80));
    UiTreeCanvasRenderer::new(theme).render(
        &mut hovered,
        hovered_root.root(),
        render_area(180, 80),
    );

    assert!(diff_in_rect(&normal, &hovered, 0, 0, 180, 20) > 0);
    assert_eq!(
        0,
        diff_in_rect(&normal, &hovered, 0, 20, 180, 42),
        "hover surface must not change pixels below the clipped visible hit height"
    );
}

#[test]
fn text_right_padding_constrains_wrap_area() {
    let theme = ThemeSnapshot::light();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut no_padding = Canvas::new(260, 120, palette.background);
    let mut padded = Canvas::new(260, 120, palette.background);
    let text = "wide text reaches the reserved right side before clipping";

    UiTreeCanvasRenderer::new(theme.clone()).render(
        &mut no_padding,
        UiTree::new(Text::new(text).wrap(UiTextWrapMode::Wrap)).root(),
        render_area(260, 120),
    );
    UiTreeCanvasRenderer::new(theme).render(
        &mut padded,
        UiTree::new(Text::new(text).wrap(UiTextWrapMode::Wrap).common(
            UiCommonProps::default().padding(UiEdgeInsets {
                right: UiDimension::Px(120),
                ..UiEdgeInsets::default()
            }),
        ))
        .root(),
        render_area(260, 120),
    );

    assert!(rect_has_content(
        &no_padding,
        palette.background,
        150,
        8,
        255,
        28
    ));
    assert!(!rect_has_content(
        &padded,
        palette.background,
        150,
        8,
        255,
        28
    ));
}
