use super::*;

#[test]
fn logical_cursor_clips_fixed_text_accordion_and_row_to_declared_height() {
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
    let fixed_nodes = [
        UiNode::new(UiNodeKind::Text, "fixed text").height(UiDimension::px(10)),
        UiNode::new(UiNodeKind::Accordion, "fixed accordion").height(UiDimension::px(10)),
        UiNode::new(UiNodeKind::Row, "")
            .height(UiDimension::px(10))
            .child(UiNode::new(UiNodeKind::Text, "row child")),
        UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .height(UiDimension::px(10))
            .child(UiNode::new(UiNodeKind::Text, "hover child")),
    ];

    for node in fixed_nodes {
        let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut logical_y = 31.5;
        renderer.render_node_with_logical_cursor(
            &mut canvas,
            &node,
            0,
            &mut logical_y,
            area,
            palette,
        );

        assert_eq!(
            41.5, logical_y,
            "fixed nodes must advance by their declared height without leaking child layout"
        );
    }
}

#[test]
fn logical_cursor_dispatches_absolute_stack_and_skips_outside_integer_node() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = fractional_renderer(theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 20,
        scroll_y: 0.0,
    };
    assert_absolute_overlay_cursor(&renderer, area, palette);
    assert_outside_cursor_is_not_painted(&renderer, area, palette);
}

pub(super) fn assert_absolute_overlay_cursor(
    renderer: &UiTreeCanvasRenderer,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let overlay = UiNode::new(UiNodeKind::Stack, "")
        .height(UiDimension::px(20))
        .child(
            UiNode::new(UiNodeKind::Button, "overlay")
                .height(UiDimension::px(20))
                .position(UiPosition::Absolute),
        );
    let mut overlay_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut overlay_y = 31.5;
    renderer.render_node_with_logical_cursor(
        &mut overlay_canvas,
        &overlay,
        0,
        &mut overlay_y,
        area,
        palette,
    );
    assert_eq!(
        51.5, overlay_y,
        "absolute stack must consume its frame height"
    );
}

pub(super) fn assert_outside_cursor_is_not_painted(
    renderer: &UiTreeCanvasRenderer,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let outside = UiNode::new(UiNodeKind::Button, "outside");
    let expected_height =
        renderer.measured_scroll_node_height(&outside, renderer.text_context(palette), 0, area)
            as f32;
    let mut outside_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
    let mut outside_y = 40.5;
    renderer.render_node_with_logical_cursor(
        &mut outside_canvas,
        &outside,
        0,
        &mut outside_y,
        area,
        palette,
    );
    assert_eq!(40.5 + expected_height, outside_y);
    assert!(
        outside_canvas
            .pixels()
            .iter()
            .all(|pixel| *pixel == palette.background),
        "a node wholly outside the viewport must not paint"
    );
}
