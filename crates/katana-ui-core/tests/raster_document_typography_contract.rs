#![cfg(feature = "raster-host")]

use katana_ui_core::{
    atom::Text,
    raster_host::{
        Canvas, UiTreeCanvasRenderer, UiTreeDocumentTypography, UiTreeRenderArea,
        UiTreeTextRoleBaselineTypography, UiTreeTextRoleTypography,
    },
    theme::ThemeSnapshot,
};

#[test]
fn public_raster_typography_exposes_higher_heading_builders() {
    const H4: UiTreeTextRoleBaselineTypography =
        UiTreeTextRoleBaselineTypography::new(17.507, 26.5, 15.5);
    const H5: UiTreeTextRoleBaselineTypography =
        UiTreeTextRoleBaselineTypography::new(16.338, 24.5, 14.5);
    const H6: UiTreeTextRoleTypography = UiTreeTextRoleTypography::new(15.169, 23, 0);
    const TYPOGRAPHY: UiTreeDocumentTypography = UiTreeDocumentTypography::new()
        .with_heading_4_baseline(H4)
        .with_heading_5_baseline(H5)
        .with_heading_6(H6);

    let copied = TYPOGRAPHY;
    let _: UiTreeDocumentTypography = copied;
}

#[test]
fn markdown_h1_matches_regular_weight_reference_at_both_scales() {
    const BACKGROUND: u32 = 0x000000;
    const AREA: UiTreeRenderArea = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 320,
        height: 64,
        scroll_y: 0.0,
    };
    let metrics = UiTreeTextRoleBaselineTypography::new(21.0, 40.0, 25.0);
    let typography = UiTreeDocumentTypography::new()
        .with_body_baseline(metrics)
        .with_heading_1_baseline(metrics);
    let renderer =
        UiTreeCanvasRenderer::with_document_typography(ThemeSnapshot::dark(), typography);
    for scale in [1.0, 2.0] {
        let paint = |role| {
            let node = Text::new("Heading Text").text_role(role).into();
            let mut canvas = Canvas::new_scaled(AREA.width, AREA.height, scale, BACKGROUND);
            renderer.render(&mut canvas, &node, AREA);
            canvas
        };
        let reference = paint("body");
        assert!(reference.non_background_pixels(BACKGROUND) > 100);
        let heading = paint("heading");
        assert!(
            heading.pixels() == reference.pixels(),
            "scale={scale}, H1 ink pixels={}, regular ink pixels={}",
            heading.non_background_pixels(BACKGROUND),
            reference.non_background_pixels(BACKGROUND),
        );
    }
}
