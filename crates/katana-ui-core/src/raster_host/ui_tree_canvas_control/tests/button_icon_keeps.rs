use super::*;

#[test]
fn loading_renderer_changes_pixels_by_animation_phase() {
    let first = render_spinner(0);
    let second = render_spinner(1);

    assert_ne!(first.pixels(), second.pixels());
}

#[test]
fn icon_button_keeps_transparent_base_until_hover_border() {
    let canvas = render_button(UiVariant::Icon);
    let palette = palette();

    assert_eq!(0, count_color(&canvas, palette.selection));
    assert_eq!(0, count_color(&canvas, palette.muted_border));
}

#[test]
fn outline_button_keeps_outline_base() {
    let canvas = render_button(UiVariant::Outline);
    let palette = palette();

    assert_eq!(0, count_color(&canvas, palette.selection));
    assert!(count_color(&canvas, palette.muted_border) > 0);
}

#[test]
fn surface_icon_button_draws_icon_without_label_text_run() {
    let canvas = render_surface_icon_button();
    let icon_pixels = count_non_background(&canvas);

    assert!(
        icon_pixels >= 60,
        "surface icon raster must be visible enough for Retina diagram controls: icon_pixels={icon_pixels}"
    );
    assert!(
        canvas.text_runs().is_empty(),
        "surface icon controls must not render fallback text labels"
    );
}

#[test]
fn surface_overlay_icon_button_keeps_katana_transparent_button_fill() {
    let canvas = render_surface_icon_button();
    let palette = palette();

    assert_eq!(
        0,
        count_color(&canvas, palette.visual.surface),
        "KatanA diagram controls keep transparent button fill until hover"
    );
    assert_eq!(
        0,
        count_color(&canvas, palette.visual.border),
        "KatanA diagram controls do not draw a permanent square button border"
    );
}

#[test]
fn toggle_can_draw_its_label_for_embedded_control_hosts() {
    let node: UiNode = Toggle::new("Enabled").into();
    let mut canvas = Canvas::new(180, 48, BACKGROUND);
    let text = TextRenderer::load(&UiCoreFacade::default(), "body");
    let mut y = 6;

    super::super::UiTreeControlRenderer::draw_toggle(
        &mut canvas,
        &text,
        &node,
        6,
        &mut y,
        palette(),
        true,
    );

    assert!(canvas.text_runs().iter().any(|run| run.text() == "Enabled"));
}

pub(super) fn render_spinner(phase: u16) -> Canvas {
    let mut node: UiNode = Spinner::new("Loading").into();
    node = node.interaction(UiInteractionState {
        animation_phase: phase,
        ..UiInteractionState::default()
    });
    let tree = UiTree::new(node);
    let mut canvas = Canvas::new(140, 40, 0x111111);
    UiTreeCanvasRenderer::new(ThemeSnapshot::dark()).render(
        &mut canvas,
        tree.root(),
        UiTreeRenderArea {
            x: 4,
            y: 4,
            width: 120,
            height: 32,
            scroll_y: 0.0,
        },
    );
    canvas
}

pub(super) fn render_button(variant: UiVariant) -> Canvas {
    let node: UiNode = Button::new("")
        .variant(variant)
        .width(UiDimension::px(28))
        .height(UiDimension::px(28))
        .into();
    let mut canvas = Canvas::new(40, 40, BACKGROUND);
    let text = TextRenderer::load(&UiCoreFacade::default(), "body");
    let mut y = 6;
    super::super::UiTreeControlRenderer::draw_button(
        &mut canvas,
        &text,
        &node,
        6,
        &mut y,
        palette(),
    );
    canvas
}

pub(super) fn render_surface_icon_button() -> Canvas {
    const MATERIAL_PAN_UP: &str = r##"<svg fill="#FFFFFF" xmlns="http://www.w3.org/2000/svg" height="24" viewBox="0 -960 960 960" width="24"><path d="M440-647 244-451q-12 12-28 11.5T188-452q-11-12-11.5-28t11.5-28l264-264q6-6 13-8.5t15-2.5q8 0 15 2.5t13 8.5l264 264q11 11 11 27.5T772-452q-12 12-28.5 12T715-452L520-647v447q0 17-11.5 28.5T480-160q-17 0-28.5-11.5T440-200v-447Z"/></svg>"##;
    let node: UiNode = Button::new("pan-up")
        .variant(UiVariant::Icon)
        .width(UiDimension::px(28))
        .height(UiDimension::px(28))
        .into();
    let node = node
        .icon(UiIconProps::new(MATERIAL_PAN_UP).role("surface.pan-up"))
        .style_class("surface-overlay-button");
    let mut canvas = Canvas::new(40, 40, BACKGROUND);
    let text = TextRenderer::load(&UiCoreFacade::default(), "body");
    let mut y = 6;
    super::super::UiTreeControlRenderer::draw_button(
        &mut canvas,
        &text,
        &node,
        6,
        &mut y,
        palette(),
    );
    canvas
}

pub(super) fn palette() -> UiTreeCanvasPalette {
    UiTreeCanvasPalette::from_theme(&ThemeSnapshot::dark())
}

pub(super) fn count_color(canvas: &Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(super) fn count_non_background(canvas: &Canvas) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel != BACKGROUND)
        .count()
}
