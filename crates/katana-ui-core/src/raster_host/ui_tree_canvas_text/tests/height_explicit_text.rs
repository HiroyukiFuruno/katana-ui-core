use super::*;

#[test]
fn explicit_document_height_does_not_clip_taller_raster_line() {
    let metrics = UiTreeTextMetrics {
        font_size: 24.79,
        line_height: 36,
        line_box_height: 36.0,
        top_margin: 0,
        baseline_from_line_box_top: None,
        background_height: 34,
        highlight_height: 34,
        underline_offset: 30,
        strikethrough_offset: 17,
        raster_vertical_scale: 1.0,
    };

    assert_eq!(45, text_clip_height(34, 1, metrics));
}

#[test]
fn explicit_document_height_includes_top_margin_in_clip_height() {
    let metrics = UiTreeTextMetrics {
        font_size: 19.83,
        line_height: 34,
        line_box_height: 34.0,
        top_margin: 29,
        baseline_from_line_box_top: None,
        background_height: 34,
        highlight_height: 5,
        underline_offset: 24,
        strikethrough_offset: 14,
        raster_vertical_scale: 1.0,
    };

    assert_eq!(70, text_clip_height(47, 1, metrics));
}

#[test]
fn explicit_text_height_never_truncates_measured_content() {
    let resolve_height =
        std::hint::black_box(explicit_or_content_height as fn(usize, usize) -> usize);
    assert_eq!(
        42,
        resolve_height(std::hint::black_box(20), std::hint::black_box(42))
    );
    assert_eq!(
        42,
        resolve_height(std::hint::black_box(42), std::hint::black_box(20))
    );
    assert_eq!(
        20,
        resolve_height(std::hint::black_box(20), std::hint::black_box(5))
    );
    assert_eq!(
        42,
        resolve_height(std::hint::black_box(0), std::hint::black_box(42))
    );
}

#[test]
fn table_measurement_expands_past_underestimated_viewer_height() {
    let context = text_context();
    let node = table_node_with_height(std::hint::black_box(80_u16));
    let area = render_area();

    let height = UiTreeTextRenderer::measure_node_height(context, &node, 56, area);

    assert_eq!(132, height);
}

#[test]
fn table_draw_advances_past_underestimated_viewer_height() {
    let context = text_context();
    let node = table_node_with_height(std::hint::black_box(80_u16));
    let area = render_area();
    let mut canvas = Canvas::new(320, 220, 0xffffff);
    let mut y = 12;

    UiTreeTextRenderer::draw_node(&mut canvas, context, &node, 56, &mut y, area);

    assert_eq!(144, y);
}

#[test]
fn text_node_left_margin_moves_rendered_ink_origin() {
    let context = text_context();
    let node = Text::new("Margin")
        .common(UiCommonProps::default().margin(UiEdgeInsets {
            left: UiDimension::Px(40),
            ..UiEdgeInsets::default()
        }))
        .into();
    let area = render_area();
    let mut canvas = Canvas::new(320, 120, 0xffffff);
    let mut y = 12;

    UiTreeTextRenderer::draw_node(&mut canvas, context, &node, 56, &mut y, area);

    let (min_x, _) = horizontal_non_background_bounds(&canvas, 0xffffff).kuc_unwrap();
    assert!(
        min_x >= 96,
        "text ink must start after the 40px left margin: min_x={min_x}"
    );
}

#[test]
fn logical_text_cursor_uses_explicit_height_and_table_content_height() {
    let context = text_context();
    let area = render_area();
    let mut canvas = Canvas::new(320, 220, 0xffffff);
    let explicit = table_node_with_height(80);
    let table: UiNode = Text::new("Header\nTable after list")
        .text_role("table")
        .into();
    let mut logical_y = 0.0;

    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &explicit,
        56,
        &mut logical_y,
        area,
    );
    assert_eq!(80.0, logical_y);

    UiTreeTextRenderer::draw_node_with_logical_cursor(
        &mut canvas,
        context,
        &table,
        56,
        &mut logical_y,
        area,
    );
    assert_eq!(212.0, logical_y);
}

pub(super) fn text_context() -> UiTreeTextContext<'static> {
    let facade = Box::leak(Box::new(UiCoreFacade::default()));
    let text = Box::leak(Box::new(TextRenderer::load(facade, "body")));
    let export_text = Box::leak(Box::new(TextRenderer::load(facade, "body")));
    let code_text = Box::leak(Box::new(TextRenderer::load(facade, "code")));
    UiTreeTextContext {
        text,
        export_text,
        code_text,
        palette: UiTreeCanvasPalette::from_theme(&ThemeSnapshot::light()),
        typography: UiTreeDocumentTypography::default(),
    }
}

pub(super) fn table_node_with_height(height: u16) -> UiNode {
    let node: UiNode = Text::new("Header\nTable after list")
        .text_role("table")
        .into();
    node.height(UiDimension::Px(height))
}
