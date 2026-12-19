use super::{ScrollDrawContext, draw_scroll_area, draw_visible_node, partial_scroll_source_offset};

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::raster_host::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

use crate::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};

use crate::render_model::{
    UiDimension, UiGridCell, UiGridCellAppearance, UiGridProps, UiGridViewport, UiNode, UiNodeKind,
    UiRect, UiScrollAreaProps, UiTextProps,
};

use crate::theme::ThemeSnapshot;

use katana_ui_core::atom::Text;

use katana_ui_core::render_model::{UiTextSpan, UiTextSpanStyle};

#[test]
fn scroll_area_preserves_fractional_text_origin_for_following_non_text_child() {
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
    let node = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: 180,
            viewport_height: 80,
            content_width: 180,
            content_height: 80,
            ..UiScrollAreaProps::default()
        })
        .child(Text::new("first").text_role("body"))
        .child(UiNode::new(UiNodeKind::Button, "button").height(UiDimension::px(20)));
    let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
    let mut y = 0;

    draw_scroll_area(&renderer, &mut canvas, &node, 0, &mut y, area, palette);

    let physical_width = canvas.width();
    assert_ne!(
        palette.selection,
        canvas.pixels()[62 * physical_width],
        "the following non-Text child must not floor 31.5px to physical row 62"
    );
    assert_eq!(
        palette.selection,
        canvas.pixels()[63 * physical_width],
        "the following non-Text child must begin at physical row 63 at scale 2"
    );
}

fn assert_fractional_direct_children(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    node: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
) {
    let mut logical_y = 0.0;
    let mut render_y = 0.0;
    {
        let mut context = ScrollDrawContext {
            renderer,
            canvas,
            source_y: 0.0,
            area,
            palette,
            text_context: renderer.text_context(palette),
        };
        for child in node.children() {
            draw_visible_node(&mut context, child, 0, &mut logical_y, &mut render_y);
        }
    }
    assert_eq!(63.0, logical_y);
    assert_ne!(palette.background, canvas.pixels()[62 * canvas.width()]);
    assert_ne!(palette.background, canvas.pixels()[63 * canvas.width()]);
}

fn highlighted_text_node(label: &str) -> UiNode {
    UiNode::from(Text::new(label)).text(UiTextProps {
        role: "body".to_owned(),
        spans: vec![UiTextSpan {
            text: label.into(),
            style: UiTextSpanStyle {
                current_highlight: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        }],
        ..UiTextProps::default()
    })
}

#[path = "tests/scroll_fractional_height.rs"]
mod scroll_fractional_height;
