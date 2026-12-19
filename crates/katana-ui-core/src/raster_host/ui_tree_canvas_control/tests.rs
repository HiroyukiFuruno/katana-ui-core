use super::super::canvas::Canvas;

use super::super::text::TextRenderer;

use super::super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::super::ui_tree_canvas_hit_metrics::TEXT_HEIGHT;

use super::super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::super::ui_tree_canvas_types::UiTreeRenderArea;

use super::BUTTON_DEFAULT_ROW_GAP;

use katana_ui_core::atom::{Button, Spinner, Toggle};

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{
    UiDimension, UiIconProps, UiInteractionState, UiNode, UiNodeKind, UiTree, UiVariant,
};

use katana_ui_core::theme::ThemeSnapshot;

const BACKGROUND: u32 = 0x101010;

#[test]
fn control_proxies_preserve_default_button_advance_and_entry_dispatch() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let text = TextRenderer::load(&UiCoreFacade::new(theme), "body");
    let mut canvas = Canvas::new(320, 100, BACKGROUND);
    let mut y = 0;
    let button: UiNode = Button::new("Default").into();

    super::UiTreeControlRenderer::draw_button(&mut canvas, &text, &button, 0, &mut y, palette);
    assert_eq!(TEXT_HEIGHT + BUTTON_DEFAULT_ROW_GAP, y);

    let input = UiNode::new(UiNodeKind::Input, "Input").placeholder("value");
    super::UiTreeControlRenderer::draw_text_entry(
        &mut canvas,
        &text,
        &input,
        0,
        &mut y,
        palette,
        false,
    );
    let select = UiNode::new(UiNodeKind::SelectBox, "Select").placeholder("choice");
    super::UiTreeControlRenderer::draw_select(
        &mut canvas,
        &text,
        &select,
        0,
        &mut y,
        palette,
        false,
    );

    assert!(canvas.pixels().contains(&palette.selection));
}

#[path = "tests/button_icon_keeps.rs"]
mod button_icon_keeps;
