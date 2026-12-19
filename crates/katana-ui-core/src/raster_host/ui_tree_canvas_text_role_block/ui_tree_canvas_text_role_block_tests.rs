use super::*;
use katana_ui_core::render_model::{
    UiBorder, UiCommonProps, UiDimension, UiEdgeInsets, UiInteractionState, UiNodeKind, UiTextProps,
};
use katana_ui_core::theme::ThemeSnapshot;

const WIDTH: usize = 120;
const HEIGHT: usize = 80;

#[test]
fn table_placeholder_is_a_rendering_noop() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT, 0x101010);
    let before = canvas.pixels().to_vec();
    let node = UiNode::new(UiNodeKind::Text, "table");

    draw_table(
        &mut canvas,
        8,
        8,
        area(),
        palette(),
        UiTreeTextMetrics::for_node(&node),
    );

    assert_eq!(before, canvas.pixels());
}

#[test]
fn hovered_quote_and_media_error_use_semantic_backgrounds() {
    let palette = palette();
    let node = UiNode::new(UiNodeKind::Text, "quote").interaction(UiInteractionState {
        hovered: true,
        ..UiInteractionState::default()
    });
    let metrics = UiTreeTextMetrics::for_node(&node);
    let mut quote = Canvas::new(WIDTH, HEIGHT, palette.background);
    let mut error = Canvas::new(WIDTH, HEIGHT, palette.background);

    draw_quote(&mut quote, &node, 8, 8, area(), palette, metrics);
    draw_media_error(&mut error, 8, 8, area(), palette, metrics);

    assert_eq!(palette.hover_background, quote.pixels()[8 * WIDTH + 12]);
    assert_eq!(palette.danger_accent, error.pixels()[8 * WIDTH + 8]);
    assert_eq!(palette.alert_background, error.pixels()[8 * WIDTH + 20]);
}

#[test]
fn heading_code_and_quote_cover_border_depth_padding_and_hover_variants() {
    let palette = palette();
    let mut canvas = Canvas::new(WIDTH, HEIGHT, palette.background);
    assert_heading_border_variants(&mut canvas, palette);
    assert_code_border_variants(&mut canvas, palette);
    assert_hovered_quote_variant(&mut canvas, palette);
}

fn assert_heading_border_variants(canvas: &mut Canvas, palette: UiTreeCanvasPalette) {
    let heading = UiNode::new(UiNodeKind::Text, "heading").text(UiTextProps {
        role: "heading".to_owned(),
        ..UiTextProps::default()
    });
    let heading_metrics = UiTreeTextMetrics::for_node(&heading);
    draw_heading(
        canvas,
        &heading,
        INSET,
        INSET,
        area(),
        palette,
        heading_metrics,
    );
    assert_eq!(0, canvas.non_background_pixels(palette.background));

    let heading = heading.border(UiBorder::solid(1, 0, "heading.border"));
    draw_heading(
        canvas,
        &heading,
        INSET,
        INSET,
        area(),
        palette,
        UiTreeTextMetrics::for_node(&heading),
    );
    assert!(canvas.pixels().contains(&palette.selection));
}

fn assert_code_border_variants(canvas: &mut Canvas, palette: UiTreeCanvasPalette) {
    for common in [
        UiCommonProps::default(),
        UiCommonProps::default().border(UiBorder::solid(1, 0, "code.border")),
        UiCommonProps::default()
            .border(UiBorder::solid(1, 0, "code.border"))
            .margin(UiEdgeInsets {
                left: UiDimension::Px(LIST_INDENT),
                ..UiEdgeInsets::default()
            }),
    ] {
        let code = UiNode::new(UiNodeKind::Text, "code")
            .text(UiTextProps {
                role: "code".to_owned(),
                ..UiTextProps::default()
            })
            .common(common)
            .height(UiDimension::Px(BLOCK_HEIGHT));
        draw_code(
            canvas,
            &code,
            INSET,
            INSET,
            area(),
            palette,
            UiTreeTextMetrics::for_node(&code),
        );
    }
    assert!(canvas.pixels().contains(&palette.code_background));
    assert!(canvas.pixels().contains(&palette.muted_border));
}

fn assert_hovered_quote_variant(canvas: &mut Canvas, palette: UiTreeCanvasPalette) {
    let quote = UiNode::new(UiNodeKind::Text, "quote")
        .text(UiTextProps {
            role: "blockquote".to_owned(),
            ..UiTextProps::default()
        })
        .common(
            UiCommonProps::default()
                .margin(UiEdgeInsets {
                    left: UiDimension::Px(NESTED_INDENT),
                    ..UiEdgeInsets::default()
                })
                .padding(UiEdgeInsets {
                    left: UiDimension::Px(QUOTE_INDENT),
                    ..UiEdgeInsets::default()
                }),
        )
        .interaction(UiInteractionState {
            hovered: true,
            ..UiInteractionState::default()
        });
    draw_quote(
        canvas,
        &quote,
        INSET,
        INSET,
        area(),
        palette,
        UiTreeTextMetrics::for_node(&quote),
    );
    assert!(canvas.pixels().contains(&palette.hover_background));
}

fn palette() -> UiTreeCanvasPalette {
    UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark())
}

fn area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: WIDTH,
        height: HEIGHT,
        scroll_y: 0.0,
    }
}

const INSET: usize = 4;
const LIST_INDENT: u16 = 32;
const BLOCK_HEIGHT: u16 = 56;
const NESTED_INDENT: u16 = 64;
const QUOTE_INDENT: u16 = 28;
