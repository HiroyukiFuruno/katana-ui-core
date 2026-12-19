use super::*;

#[test]
fn nested_containers_preserve_fractional_child_extents() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    let column = UiNode::new(UiNodeKind::Column, "")
        .child(UiNode::new(UiNodeKind::Column, "").child(
            UiNode::new(UiNodeKind::Text, "first").text(UiTextProps {
                role: "body".to_owned(),
                ..UiTextProps::default()
            }),
        ))
        .child(UiNode::new(UiNodeKind::Column, "").child(
            UiNode::new(UiNodeKind::Text, "second").text(UiTextProps {
                role: "body".to_owned(),
                ..UiTextProps::default()
            }),
        ));
    let mut canvas = Canvas::new(240, 120, palette.background);
    let mut y = 0;
    renderer.draw_container(
        &mut canvas,
        &column,
        0,
        &mut y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        },
        palette,
    );

    assert_eq!(63, y);
}

#[test]
fn logical_container_cursor_renders_fixed_and_hover_surface_children() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(
            UiNode::new(UiNodeKind::Card, "Card")
                .common(
                    UiCommonProps::default()
                        .height(UiDimension::px(40))
                        .padding(UiEdgeInsets::axis(UiDimension::px(3), UiDimension::px(2))),
                )
                .child(UiNode::new(UiNodeKind::Text, "clipped first"))
                .child(UiNode::new(UiNodeKind::Text, "clipped second")),
        )
        .child(
            UiNode::new(UiNodeKind::Stack, "")
                .visual_role(UiVisualRole::HoverSurface)
                .child(UiNode::new(UiNodeKind::Text, "hover first"))
                .child(UiNode::new(UiNodeKind::Text, "hover second")),
        );
    let mut canvas = Canvas::new(180, 120, palette.background);
    let mut y = 0;

    renderer.draw_container(
        &mut canvas,
        &root,
        0,
        &mut y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 120,
            scroll_y: 0.0,
        },
        palette,
    );

    assert_eq!(
        80, y,
        "a fixed-height child must advance its parent by its declared height"
    );
    assert!(
        canvas.pixels()[64 * canvas.width()] != palette.background,
        "an auto-height hover surface must paint after its children"
    );
}

#[test]
fn logical_cursor_renders_open_accordion_and_auto_height_hover_surface() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = fractional_renderer(theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 120,
        scroll_y: 0.0,
    };
    let open = UiInteractionState {
        open: true,
        ..UiInteractionState::default()
    };
    let accordion = UiNode::new(UiNodeKind::Accordion, "open")
        .interaction(open)
        .child(UiNode::new(UiNodeKind::Text, "accordion child"));
    let hover_surface = UiNode::new(UiNodeKind::Stack, "")
        .visual_role(UiVisualRole::HoverSurface)
        .child(UiNode::new(UiNodeKind::Text, "hover child"));
    let root = UiNode::new(UiNodeKind::Column, "")
        .child(accordion)
        .child(hover_surface);
    let expected_height =
        renderer.measured_scroll_node_height(&root, renderer.text_context(palette), 0, area) as f32;
    let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut logical_y = 0.5;
    renderer.render_node_with_logical_cursor(&mut canvas, &root, 0, &mut logical_y, area, palette);

    assert_eq!(0.5 + expected_height, logical_y);
    assert!(
        canvas.non_background_pixels(palette.background) > 0,
        "open accordion children and an auto-height hover surface must paint"
    );
}

pub(super) fn fractional_renderer(theme: ThemeSnapshot) -> UiTreeCanvasRenderer {
    UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    )
}
