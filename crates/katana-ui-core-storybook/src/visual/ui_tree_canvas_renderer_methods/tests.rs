const FIXED_HEIGHT: u16 = 24;
const CONTAINER_WIDTH: usize = 180;
const LABEL_HEIGHT: usize = 40;
const OFFSCREEN_Y: usize = 70;
const OFFSCREEN_HEIGHT: usize = 5;
const OVERLAY_HEIGHT: u16 = 20;
use super::*;
use katana_ui_core::render_model::{UiDimension, UiInteractionState, UiPosition, UiTextProps};
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn container_renderer_covers_fixed_clip_offscreen_child_and_invisible_overlay() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let renderer = UiTreeCanvasRenderer::new(theme);
    let mut canvas = Canvas::new(180, 80, palette.background);
    assert_fixed_and_labeled_container(&renderer, &mut canvas, palette);
    assert_offscreen_child_advances_cursor(&renderer, &mut canvas, palette);
    assert_overlay_stack_advances_cursor(&renderer, &mut canvas, palette);
}

fn assert_fixed_and_labeled_container(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let fixed = UiNode::new(UiNodeKind::Column, "fixed")
        .height(UiDimension::px(FIXED_HEIGHT))
        .child(UiNode::new(UiNodeKind::Text, "first"))
        .child(UiNode::new(UiNodeKind::Text, "second"));
    let mut y = 0;
    renderer.draw_container(
        canvas,
        &fixed,
        0,
        &mut y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: CONTAINER_WIDTH,
            height: FIXED_HEIGHT as usize,
            scroll_y: 0.0,
        },
        palette,
    );

    let labeled = UiNode::new(UiNodeKind::Card, "labeled");
    let mut labeled_y = 0;
    renderer.draw_container(
        canvas,
        &labeled,
        0,
        &mut labeled_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: CONTAINER_WIDTH,
            height: LABEL_HEIGHT,
            scroll_y: 0.0,
        },
        palette,
    );
    assert!(labeled_y >= TEXT_HEIGHT);
}

fn assert_offscreen_child_advances_cursor(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let offscreen =
        UiNode::new(UiNodeKind::Column, "").child(UiNode::new(UiNodeKind::Text, "outside"));
    let mut offscreen_y = 0;
    renderer.draw_container(
        canvas,
        &offscreen,
        0,
        &mut offscreen_y,
        UiTreeRenderArea {
            x: 0,
            y: OFFSCREEN_Y,
            width: CONTAINER_WIDTH,
            height: OFFSCREEN_HEIGHT,
            scroll_y: 0.0,
        },
        palette,
    );
    assert!(offscreen_y > 0);
}

fn assert_overlay_stack_advances_cursor(
    renderer: &UiTreeCanvasRenderer,
    canvas: &mut Canvas,
    palette: UiTreeCanvasPalette,
) {
    let overlay = UiNode::new(UiNodeKind::Stack, "")
        .height(UiDimension::px(OVERLAY_HEIGHT))
        .child(UiNode::new(UiNodeKind::Button, "absolute").position(UiPosition::Absolute));
    let mut overlay_y = 100;
    renderer.draw_overlay_stack(
        canvas,
        &overlay,
        0,
        &mut overlay_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: CONTAINER_WIDTH,
            height: OVERLAY_HEIGHT as usize,
            scroll_y: 0.0,
        },
        palette,
    );
    assert_eq!(120, overlay_y);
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
