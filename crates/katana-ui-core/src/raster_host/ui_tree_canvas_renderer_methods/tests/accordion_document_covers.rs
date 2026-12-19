use super::*;

#[test]
fn integer_child_starts_at_fractional_text_boundary_on_scaled_canvas() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
    );
    let column: UiNode = UiNode::new(UiNodeKind::Column, "")
        .child(Text::new("first").text_role("body"))
        .child(UiNode::new(UiNodeKind::Button, "button").height(UiDimension::px(20)));
    let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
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

    let physical_width = canvas.width();
    assert_ne!(
        palette.selection,
        canvas.pixels()[62 * physical_width],
        "a 31.5px text extent must not let the following button overwrite physical row 62"
    );
    assert_eq!(
        palette.selection,
        canvas.pixels()[63 * physical_width],
        "a 31.5px text extent must place the following button at physical row 63 at scale 2"
    );
    assert_eq!(52, y, "the integer child keeps the existing logical extent");
}

#[test]
fn accordion_renderer_covers_document_and_storybook_open_states() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let mut canvas = Canvas::new(240, 180, palette.background);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 180,
        scroll_y: 0.0,
    };
    let open = UiInteractionState {
        open: true,
        ..UiInteractionState::default()
    };
    let document = UiNode::new(UiNodeKind::Accordion, "Document")
        .text(UiTextProps {
            role: "html-accordion".to_string(),
            ..UiTextProps::default()
        })
        .interaction(open.clone())
        .child(UiNode::new(UiNodeKind::Text, "Body"));
    let storybook_open = UiNode::new(UiNodeKind::Accordion, "Story")
        .interaction(open)
        .child(UiNode::new(UiNodeKind::Text, "Body"));
    let storybook_closed = UiNode::new(UiNodeKind::Accordion, "Closed");
    let mut y = 0;

    renderer.draw_accordion(&mut canvas, &document, 0, &mut y, area, palette);
    renderer.draw_accordion(&mut canvas, &storybook_open, 0, &mut y, area, palette);
    renderer.draw_accordion(&mut canvas, &storybook_closed, 0, &mut y, area, palette);
    let _ = renderer.settings_context(area, palette);

    assert!(
        canvas
            .pixels()
            .iter()
            .any(|pixel| *pixel != palette.background)
    );
}

#[test]
fn accordion_renderer_covers_document_label_baseline_override() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let low_baseline = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(24.0, 40.0, 8.0));
    let high_baseline = UiTreeDocumentTypography::new()
        .with_body_baseline(UiTreeTextRoleBaselineTypography::new(24.0, 40.0, 18.0));
    let low_renderer = UiTreeCanvasRenderer::with_document_typography(theme.clone(), low_baseline);
    let high_renderer =
        UiTreeCanvasRenderer::with_document_typography(theme.clone(), high_baseline);

    for role in ["html-accordion", "html-accordion-preview"] {
        assert_document_accordion_baseline_override(&low_renderer, &high_renderer, palette, role);
    }
}

pub(super) fn assert_document_accordion_baseline_override(
    low_renderer: &UiTreeCanvasRenderer,
    high_renderer: &UiTreeCanvasRenderer,
    palette: UiTreeCanvasPalette,
    role: &str,
) {
    let accordion = UiNode::new(UiNodeKind::Accordion, "Document").text(UiTextProps {
        role: role.to_string(),
        ..UiTextProps::default()
    });
    /* WHY: 非ゼロの描画原点で上端クリップに基準線差分を隠させない。 */
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 240,
        height: 160,
        scroll_y: 0.0,
    };
    let mut low_canvas = Canvas::new(240, 120, palette.background);
    let mut low_y = 32;
    low_renderer.draw_accordion(&mut low_canvas, &accordion, 0, &mut low_y, area, palette);
    assert!(low_canvas.non_background_pixels(palette.background) > 0);
    let baseline_low_top = first_non_background_row(&low_canvas, palette.background);

    let mut high_canvas = Canvas::new(240, 120, palette.background);
    let mut high_y = 32;
    high_renderer.draw_accordion(&mut high_canvas, &accordion, 0, &mut high_y, area, palette);
    assert!(high_canvas.non_background_pixels(palette.background) > 0);
    let baseline_high_top = first_non_background_row(&high_canvas, palette.background);

    assert_ne!(
        baseline_high_top, baseline_low_top,
        "public baseline override should move {role} label rendering position",
    );
    assert!(baseline_high_top > baseline_low_top);
}

pub(super) fn first_non_background_row(canvas: &Canvas, background: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .position(|pixel| *pixel != background)
        .map(|index| index / canvas.width())
        .unwrap_or(0)
}
