use super::*;
use crate::raster_host::document_typography::{UiTreeDocumentTypography, UiTreeTextRoleTypography};
use katana_ui_core::{atom::Text, molecule::Accordion};

#[test]
fn legacy_text_raster_constructor_keeps_theme_document_metrics() {
    let theme = ThemeSnapshot::dark();
    let legacy_renderer = UiTreeCanvasRenderer::with_text_raster_config(
        theme.clone(),
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::System,
    );
    let default_renderer = UiTreeCanvasRenderer::new(theme);
    let node: UiNode = Text::new("body").text_role("body").into();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 100,
        scroll_y: 0.0,
    };
    let mut legacy_canvas =
        Canvas::new(area.width, area.height, legacy_renderer.palette.background);
    let mut default_canvas =
        Canvas::new(area.width, area.height, default_renderer.palette.background);
    let mut legacy_y = 0;
    let mut default_y = 0;

    legacy_renderer.render_node(
        &mut legacy_canvas,
        &node,
        0,
        &mut legacy_y,
        area,
        legacy_renderer.palette,
    );
    default_renderer.render_node(
        &mut default_canvas,
        &node,
        0,
        &mut default_y,
        area,
        default_renderer.palette,
    );

    assert_eq!(default_y, legacy_y);
    assert_eq!(default_canvas.pixels(), legacy_canvas.pixels());
}

#[test]
fn legacy_document_typography_render_keeps_the_integer_renderer_path() {
    let theme = ThemeSnapshot::dark();
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new().with_body(UiTreeTextRoleTypography::new(16.0, 23, 0)),
    );
    let root: UiNode = UiNode::new(UiNodeKind::Column, "")
        .child(Text::new("first").text_role("body"))
        .child(Text::new("second").text_role("body"));
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 100,
        scroll_y: 0.0,
    };
    let mut rendered = Canvas::new(area.width, area.height, renderer.palette.background);
    let mut expected = Canvas::new(area.width, area.height, renderer.palette.background);
    let mut expected_y = render_origin_y(&root, area);

    renderer.render(&mut rendered, &root, area);
    renderer.render_node(
        &mut expected,
        &root,
        area.x,
        &mut expected_y,
        area,
        renderer.palette,
    );

    assert_eq!(expected.pixels(), rendered.pixels());
    assert_eq!(expected.text_runs(), rendered.text_runs());
}

#[test]
fn render_node_skips_offscreen_fixed_height_and_dispatches_accordion() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let mut canvas = Canvas::new(200, 100, 0);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 100,
        scroll_y: 0.0,
    };

    let fixed = UiNode::new(UiNodeKind::Text, "outside").height(UiDimension::Px(20));
    let mut y = 120;
    renderer.render_node(&mut canvas, &fixed, 0, &mut y, area, renderer.palette);
    assert_eq!(140, y);

    let accordion = UiNode::from(Accordion::new("Details").open(true));
    let mut accordion_y = 0;
    renderer.render_node(
        &mut canvas,
        &accordion,
        0,
        &mut accordion_y,
        area,
        renderer.palette,
    );
    assert!(accordion_y > 0);
}

#[test]
fn input_family_nodes_share_the_text_entry_frame_contract() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 100,
        scroll_y: 0.0,
    };

    for kind in [
        UiNodeKind::Input,
        UiNodeKind::TextArea,
        UiNodeKind::SearchBox,
    ] {
        let node = UiNode::new(kind, "Label").placeholder("Value");
        let mut canvas = Canvas::new(area.width, area.height, renderer.palette.background);
        let mut y = 0;

        renderer.render_node(&mut canvas, &node, 0, &mut y, area, renderer.palette);

        assert_eq!(20, y, "{kind:?} must consume one entry row");
        assert!(
            canvas.text_runs().iter().any(|run| run.text() == "Value"),
            "{kind:?} must render the same placeholder value contract"
        );
    }
}

#[test]
fn select_family_nodes_share_the_selector_arrow_contract() {
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 100,
        scroll_y: 0.0,
    };

    for kind in [UiNodeKind::SelectBox, UiNodeKind::ComboBox] {
        let node = UiNode::new(kind, "Label").placeholder("Choice");
        let mut canvas = Canvas::new(area.width, area.height, renderer.palette.background);
        let mut y = 0;

        renderer.render_node(&mut canvas, &node, 0, &mut y, area, renderer.palette);

        assert_eq!(20, y, "{kind:?} must consume one selector row");
        assert!(
            canvas.pixels().contains(&renderer.palette.selection),
            "{kind:?} must render the selector affordance"
        );
    }
}
