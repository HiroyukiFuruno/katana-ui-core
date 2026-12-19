use super::*;

#[test]
fn compact_heading_2_dark_preview_keeps_readable_ink_origin() -> Result<(), String> {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(katana_ui_core::theme::FontToken {
        name: "document-body".to_string(),
        family: katana_ui_core::theme::FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("5.5 Short + Long + Short Columns")
        .text_role("heading-2")
        .into();
    let typography =
        crate::raster_host::ui_tree_canvas_text_metrics::UiTreeDocumentTypography::from_theme(
            &theme,
        );
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);
    let mut canvas = Canvas::new(640, 96, TEST_BACKGROUND);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 592,
        height: 96,
        scroll_y: 0.0,
    };

    UiTreeTextLines::draw_plain(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
                &theme,
            ),
            metrics,
        },
        area.x,
        area.x,
        20,
    );

    assert_heading_origin(
        &canvas,
        TEST_BACKGROUND,
        "dark preview heading ink must not be shifted upward into a crushed origin",
    )
}

#[test]
fn compact_heading_2_light_preview_keeps_default_ink_origin() -> Result<(), String> {
    let mut theme = ThemeSnapshot::light();
    theme.fonts.push(katana_ui_core::theme::FontToken {
        name: "document-body".to_string(),
        family: katana_ui_core::theme::FontFamily::Proportional,
        size: 14.0,
        weight: 400,
    });
    let facade = UiCoreFacade::new(theme.clone());
    let renderer = TextRenderer::load(&facade, "body");
    let node: UiNode = Text::new("5.5 Short + Long + Short Columns")
        .text_role("heading-2")
        .into();
    let typography =
        crate::raster_host::ui_tree_canvas_text_metrics::UiTreeDocumentTypography::from_theme(
            &theme,
        );
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, typography);
    let mut canvas = Canvas::new(640, 96, 0xffffff);
    let area = UiTreeRenderArea {
        x: 24,
        y: 0,
        width: 592,
        height: 96,
        scroll_y: 0.0,
    };

    UiTreeTextLines::draw_plain(
        &mut canvas,
        UiTreeTextLineContext {
            renderer: &renderer,
            code_renderer: &renderer,
            node: &node,
            area,
            palette: crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette::from_theme(
                &theme,
            ),
            metrics,
        },
        area.x,
        area.x,
        20,
    );

    assert_heading_origin(
        &canvas,
        0xffffff,
        "light preview heading ink must keep the existing KatanA reference origin",
    )
}

fn assert_heading_origin(canvas: &Canvas, background: u32, message: &str) -> Result<(), String> {
    let (top, _) = vertical_non_background_bounds(canvas, background)
        .ok_or_else(|| "heading should draw text ink".to_string())?;
    assert!(top >= 26, "{message}: top={top}");
    Ok(())
}

#[path = "ui_tree_canvas_text_lines_spacing_tests/gap_space_text.rs"]
mod gap_space_text;
