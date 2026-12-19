use super::*;

const DIAGRAM_PIXEL_RED_SHIFT: u32 = 16;

const DIAGRAM_PIXEL_GREEN_SHIFT: u32 = 8;

#[test]
fn kdv_storybook_left_pane_regression_settings_list_renders_controls() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let visual = VisualPalette::from_theme(&theme);
    let mut canvas = Canvas::new(360, 160, palette.background);
    let root = settings_list_root();

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 360,
            height: 160,
            scroll_y: 0.0,
        },
    );

    assert!(count_pixel(&canvas, palette.muted_border) > 120);
    assert!(count_pixel(&canvas, palette.code_background) > 120);
    assert!(count_pixel(&canvas, visual.accent) > 60);
}

#[test]
fn generic_toggle_uses_kuc_switch_geometry_and_theme() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let visual = VisualPalette::from_theme(&theme);
    let mut canvas = Canvas::new(80, 36, palette.background);
    let root: UiNode = Toggle::new("Dark").checked(true).into();

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 80,
            height: 36,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(visual.accent), pixel_at(&canvas, 8, 11));
    assert_ne!(Some(palette.background), pixel_at(&canvas, 46, 11));
}

#[test]
fn generic_button_hover_draws_kuc_interactive_preset_border() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(120, 40, palette.background);
    let root = UiNode::from(Button::new("copy")).interaction(hovered_interaction());

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 120,
            height: 40,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.visual.hover_border), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(palette.visual.hover_border), pixel_at(&canvas, 95, 19));
}

#[test]
fn generic_toggle_hover_draws_kuc_interactive_preset_border() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(80, 36, palette.background);
    let root = UiNode::from(Toggle::new("Dark"))
        .checked(true)
        .interaction(hovered_interaction());

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 80,
            height: 36,
            scroll_y: 0.0,
        },
    );

    assert_eq!(Some(palette.visual.hover_border), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(palette.visual.hover_border), pixel_at(&canvas, 47, 21));
}

#[test]
fn generic_text_hover_draws_kuc_hover_background_before_text() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(180, 48, palette.background);
    let root = UiNode::from(Text::new("Hover text"))
        .width(UiDimension::px(96))
        .height(UiDimension::px(28))
        .interaction(hovered_interaction());

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 48,
            scroll_y: 0.0,
        },
    );

    assert!(count_pixel(&canvas, palette.hover_background) > 200);
    assert_eq!(Some(palette.hover_background), pixel_at(&canvas, 4, 27));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 120, 27));
    assert_eq!(Some(palette.background), pixel_at(&canvas, 4, 28));
    assert!(
        rect_pixels_excluding(
            &canvas,
            0,
            0,
            96,
            28,
            &[palette.background, palette.hover_background]
        ) > 10
    );
}

fn rect_non_background_pixels(
    canvas: &Canvas,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    background: u32,
) -> usize {
    rect_pixels_excluding(canvas, x, y, width, height, &[background])
}

#[path = "ui_tree_canvas_control_tests/overlay_stack_pixels.rs"]
mod overlay_stack_pixels;
use overlay_stack_pixels::rect_pixels_excluding;
