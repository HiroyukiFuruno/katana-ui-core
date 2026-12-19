use super::*;

#[test]
fn adjacent_fractional_text_nodes_keep_their_combined_logical_extent() {
    let mut context = text_context();
    context.typography = UiTreeDocumentTypography::from_theme_with_document_typography(
        &ThemeSnapshot::light(),
        crate::raster_host::UiTreeDocumentTypography::new().with_body_baseline(
            crate::raster_host::UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5),
        ),
    );
    let first: UiNode = Text::new("first").text_role("body").into();
    let second: UiNode = Text::new("second").text_role("body").into();
    let area = render_area();
    let mut canvas = Canvas::new(320, 120, 0xffffff);
    let mut logical_y = 0.0;

    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &first,
        0,
        &mut logical_y,
        area,
    );
    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &second,
        0,
        &mut logical_y,
        area,
    );

    assert_eq!(63.0, logical_y);
}

#[test]
fn logical_text_cursor_preserves_fractional_origin_until_scaled_paint() {
    let context = text_context();
    let node: UiNode = Text::new("Current")
        .text_role("body")
        .text_spans(vec![UiTextSpan {
            text: "Current".into(),
            style: UiTextSpanStyle {
                current_highlight: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        }])
        .into();
    let mut canvas = Canvas::new_scaled(320, 120, 2.0, 0xffffff);
    let mut logical_y = 31.5;

    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &node,
        0,
        &mut logical_y,
        render_area(),
    );

    assert_eq!(0xffffff, canvas.pixels()[62 * canvas.width()]);
    assert_ne!(0xffffff, canvas.pixels()[63 * canvas.width()]);
}

#[test]
fn text_role_background_preserves_fractional_origin_until_scaled_paint() {
    let context = text_context();
    let node = UiNode::new(UiNodeKind::Text, "Quote")
        .text(UiTextProps {
            role: "blockquote".to_owned(),
            ..UiTextProps::default()
        })
        .interaction(UiInteractionState {
            hovered: true,
            ..UiInteractionState::default()
        });
    let mut canvas = Canvas::new_scaled(320, 120, 2.0, 0xffffff);
    let mut logical_y = 31.5;

    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &node,
        0,
        &mut logical_y,
        render_area(),
    );

    assert_eq!(0xffffff, canvas.pixels()[62 * canvas.width()]);
    assert_ne!(0xffffff, canvas.pixels()[63 * canvas.width()]);
}

#[test]
fn table_preserves_fractional_origin_until_scaled_paint() {
    let context = text_context();
    let table: UiNode = Text::new("| Header |\n| --- |\n| Value |")
        .text_role("table")
        .into();
    let mut canvas = Canvas::new_scaled(320, 120, 2.0, 0xffffff);

    UiTreeTextRenderer::draw_node_at_logical_y(
        &mut canvas,
        context,
        &table,
        0,
        31.5,
        render_area(),
    );

    assert_eq!(0xffffff, canvas.pixels()[62 * canvas.width()]);
    assert_ne!(
        0xffffff,
        canvas.pixels()[63 * canvas.width()],
        "the table header begins at the scale-2 physical boundary for logical y=31.5"
    );
}

#[test]
fn text_role_selects_body_export_and_code_renderers() {
    let context = text_context();

    assert!(std::ptr::eq(
        context.text,
        renderer_for_role(context.text, context.export_text, context.code_text, "body")
    ));
    assert!(std::ptr::eq(
        context.export_text,
        renderer_for_role(
            context.text,
            context.export_text,
            context.code_text,
            "document-export-body"
        )
    ));
    for role in ["code", "document-code"] {
        assert!(std::ptr::eq(
            context.code_text,
            renderer_for_role(context.text, context.export_text, context.code_text, role)
        ));
    }
}

pub(super) fn render_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 220,
        scroll_y: 0.0,
    }
}
