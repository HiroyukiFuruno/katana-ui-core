use super::{
    ParsedTable, allocate_katana_column_widths, build_layout, katana_column_widths, split_table_row,
};
use crate::raster_host::text::TextRenderer;
use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::atom::Text;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::UiDimension;

#[test]
fn table_layout_uses_explicit_viewer_width() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let node = Text::new("Header\nTable after list")
        .text_role("table")
        .width(UiDimension::Px(1168))
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 1280,
        height: 200,
        scroll_y: 0.0,
    };

    let layout = build_layout(
        &renderer,
        &node,
        56,
        area,
        UiTreeTextMetrics::for_node(&node),
    );

    assert_eq!(1168, layout.table_width);
}

#[test]
fn table_layout_uses_katana_short_long_short_column_allocation() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let node = Text::new(
        "Short | Long Column Test | Short\nID | This text is a very long line to verify horizontal scrolling and word wrapping are working correctly. | Notes",
    )
    .text_role("table")
    .width(UiDimension::Px(500))
    .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 640,
        height: 200,
        scroll_y: 0.0,
    };

    let layout = build_layout(
        &renderer,
        &node,
        0,
        area,
        UiTreeTextMetrics::for_node(&node),
    );

    assert!(
        layout.column_width(0) < layout.column_width(1),
        "short first column must not get the same width as the dominant long column"
    );
    assert!(
        layout.column_width(2) < layout.column_width(1),
        "short last column must not get the same width as the dominant long column"
    );
    assert!(
        layout.column_width(0) >= 92,
        "short text must keep enough width for KUC raster glyphs plus cell padding"
    );
    assert_eq!(500, layout.column_widths.iter().sum::<usize>());
}

#[test]
fn table_layout_uses_full_area_width_when_node_has_no_explicit_width() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let node = Text::new("Header | Value\nShort | Body")
        .text_role("table")
        .into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 960,
        height: 200,
        scroll_y: 0.0,
    };

    let layout = build_layout(
        &renderer,
        &node,
        40,
        area,
        UiTreeTextMetrics::for_node(&node),
    );

    assert_eq!(
        920, layout.table_width,
        "table must consume the remaining full Markdown row width, not a stale fixed content width"
    );
}

#[test]
fn table_layout_handles_empty_separator_and_zero_column_boundaries() {
    let facade = UiCoreFacade::default();
    let renderer = TextRenderer::load(&facade, "body");
    let empty_node = Text::new("").text_role("table").into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 120,
        scroll_y: 0.0,
    };

    let empty = build_layout(
        &renderer,
        &empty_node,
        0,
        area,
        UiTreeTextMetrics::for_node(&empty_node),
    );
    assert!(empty.rows.is_empty());
    assert!(empty.alignments.is_empty());
    assert_eq!(0, empty.column_count);
    assert_eq!(0, empty.table_width);
    assert!(empty.column_widths.is_empty());

    let parsed = ParsedTable::new("| --- | :---: | ---: |\n| A | B | C |");
    assert_eq!(1, parsed.rows.len());
    assert_eq!(3, parsed.alignments.len());
    assert_eq!(1, ParsedTable::new("|\n| A |").rows.len());
    assert_eq!(None, split_table_row("|"));
    assert!(katana_column_widths(&[], 0, 100).is_empty());
    assert!(allocate_katana_column_widths(0, 100, &[]).is_empty());
    assert_eq!(
        vec![50, 50],
        allocate_katana_column_widths(2, 100, &[(20, 0), (30, 1)])
    );
}
