use super::*;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::UiNodeKind;
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn table_draw_handles_empty_rows_missing_cells_and_zero_grid_geometry() {
    let renderer = TextRenderer::load(&UiCoreFacade::default(), "body");
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 120,
        scroll_y: 0.0,
    };
    let mut canvas = Canvas::new(240, 120, 0);

    for label in ["", "| A | B |\n| C |"] {
        let node = UiNode::new(UiNodeKind::Text, label);
        UiTreeTextTable::draw(
            &mut canvas,
            UiTreeTextTableContext {
                renderer: &renderer,
                node: &node,
                area,
                palette,
                metrics: UiTreeTextMetrics::for_node(&node),
            },
            0,
            0,
        );
    }

    let empty_layout = UiTreeCanvasTableLayout {
        rows: Vec::new(),
        alignments: Vec::new(),
        column_count: 0,
        table_width: 0,
        column_widths: Vec::new(),
    };
    draw_grid_lines(&mut canvas, 0, 0, &empty_layout, 0, 0);
    assert_eq!(
        ASCII_CELL_CHAR_WIDTH + WIDE_CELL_CHAR_WIDTH,
        estimated_cell_text_width("A界")
    );
}

#[test]
fn table_draw_paints_header_alternating_rows_and_aligned_cells() {
    let renderer = TextRenderer::load(&UiCoreFacade::default(), "body");
    let palette = UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark());
    let node = UiNode::new(
        UiNodeKind::Text,
        "| Left | Center | Right |\n| :--- | :---: | ---: |\n| a | b | c |\n| d | e | f |\n| g | h | i |",
    );
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut canvas = Canvas::new(260, 220, palette.background);
    UiTreeTextTable::draw(
        &mut canvas,
        UiTreeTextTableContext {
            renderer: &renderer,
            node: &node,
            area: UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 240,
                height: 220,
                scroll_y: 0.0,
            },
            palette,
            metrics,
        },
        0,
        0,
    );

    assert!(canvas.pixels().contains(&palette.table_header_background));
    assert!(canvas.pixels().contains(&palette.table_background));
    assert!(canvas.pixels().contains(&palette.table_even_row_background));
    assert!(canvas.pixels().contains(&palette.muted_border));
    let layout = build_layout(
        &renderer,
        &node,
        0,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 220,
            scroll_y: 0.0,
        },
        metrics,
    );
    assert!(cell_text_x("b", 0, &layout, 1) > cell_text_x("b", 0, &layout, 0));
    assert!(cell_text_x("c", 0, &layout, 2) > cell_text_x("c", 0, &layout, 1));
}
