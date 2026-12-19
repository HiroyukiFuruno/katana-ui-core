use super::*;

#[test]
fn container_keeps_fractional_extent_across_adjacent_text_nodes() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    let column: UiNode = UiNode::new(UiNodeKind::Column, "")
        .child(Text::new("first").text_role("body"))
        .child(Text::new("second").text_role("body"));
    let mut canvas = Canvas::new(180, 80, palette.background);
    let mut y = 0;

    renderer.draw_container(
        &mut canvas,
        &column,
        0,
        &mut y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        },
        palette,
    );

    assert_eq!(63, y);
}

#[test]
fn document_accordions_keep_fractional_extent_for_export_and_preview_roles() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 180,
        height: 80,
        scroll_y: 0.0,
    };

    for role in ["html-accordion", "html-accordion-preview"] {
        let column = UiNode::new(UiNodeKind::Column, "")
            .child(
                UiNode::new(UiNodeKind::Accordion, "first").text(UiTextProps {
                    role: role.to_owned(),
                    ..UiTextProps::default()
                }),
            )
            .child(
                UiNode::new(UiNodeKind::Accordion, "second").text(UiTextProps {
                    role: role.to_owned(),
                    ..UiTextProps::default()
                }),
            );
        let mut canvas = Canvas::new(180, 80, palette.background);
        let mut y = 0;

        renderer.draw_container(&mut canvas, &column, 0, &mut y, area, palette);

        assert_eq!(63, y, "{role} must retain both 31.5px header extents");
    }
}

#[test]
fn open_document_accordion_keeps_fractional_extent_across_non_text_children() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    let open = UiInteractionState {
        open: true,
        ..UiInteractionState::default()
    };
    let column = UiNode::new(UiNodeKind::Column, "")
        .child(
            UiNode::new(UiNodeKind::Accordion, "first")
                .text(UiTextProps {
                    role: "html-accordion".to_owned(),
                    ..UiTextProps::default()
                })
                .interaction(open)
                .child(UiNode::new(UiNodeKind::Button, "button").height(UiDimension::px(20))),
        )
        .child(
            UiNode::new(UiNodeKind::Accordion, "second").text(UiTextProps {
                role: "html-accordion".to_owned(),
                ..UiTextProps::default()
            }),
        );
    let mut canvas = Canvas::new(180, 120, palette.background);
    let mut y = 0;

    renderer.draw_container(
        &mut canvas,
        &column,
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

    assert_eq!(83, y);
}

#[test]
fn container_renderer_covers_fixed_clip_offscreen_child_and_invisible_overlay() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let mut canvas = Canvas::new(180, 80, palette.background);
    assert_container_cursor_paths(&renderer, &mut canvas, palette);
    assert_overlay_cursor_paths(&renderer, &mut canvas, palette);
    assert_empty_overlay_cursor_path(&renderer, &mut canvas, palette);
}

pub(super) fn assert_container_cursor_paths(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    assert_fixed_container_cursor(renderer, canvas, palette);
    assert_labeled_container_cursor(renderer, canvas, palette);
    assert_offscreen_container_cursor(renderer, canvas, palette);
}

#[test]
fn hover_surface_container_extends_child_clip_only_for_the_hover_contract() {
    let hover = UiNode::new(UiNodeKind::Column, "").visual_role(UiVisualRole::HoverSurface);
    let plain = UiNode::new(UiNodeKind::Column, "");

    assert_eq!(
        24 + TEXT_HEIGHT,
        hover_surface_child_clip_height(&hover, 24)
    );
    assert_eq!(24, hover_surface_child_clip_height(&plain, 24));
}
