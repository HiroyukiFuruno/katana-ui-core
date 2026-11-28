use super::*;

const SCROLLED_VIEWPORT_WIDTH: u32 = 120;
const SCROLLED_VIEWPORT_HEIGHT: u32 = 60;
const SCROLLED_CONTENT_HEIGHT: u32 = 80;
const SCROLLED_ROW_HEIGHT: u16 = 20;
const SCROLLED_ORIGIN_X: usize = 10;
const SCROLLED_ORIGIN_Y: usize = 40;
const SCROLLED_CANVAS_WIDTH: usize = 180;

pub(super) fn scrolled_root() -> UiNode {
    UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: SCROLLED_VIEWPORT_WIDTH,
            viewport_height: SCROLLED_VIEWPORT_HEIGHT,
            content_height: SCROLLED_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    UiNode::from(Text::new("hidden")).height(UiDimension::px(SCROLLED_ROW_HEIGHT)),
                )
                .child(
                    UiNode::from(Button::new("second"))
                        .width(UiDimension::px(SCROLLED_VIEWPORT_HEIGHT as u16))
                        .height(UiDimension::px(SCROLLED_ROW_HEIGHT))
                        .host_action(UiHostActionSpec::command("second", "second")),
                ),
        )
}

pub(super) fn scrolled_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: SCROLLED_ORIGIN_X,
        y: SCROLLED_ORIGIN_Y,
        width: SCROLLED_VIEWPORT_WIDTH as usize,
        height: SCROLLED_VIEWPORT_HEIGHT as usize,
        scroll_y: f32::from(SCROLLED_ROW_HEIGHT),
    }
}

pub(super) fn assert_scrolled_hit(hit: &UiTreeHostActionHit) {
    assert_eq!("second", hit.action.action_id);
    assert_eq!(
        UiTreeHitRect {
            x: SCROLLED_ORIGIN_X,
            y: SCROLLED_ORIGIN_Y,
            width: SCROLLED_VIEWPORT_HEIGHT as usize,
            height: SCROLLED_ROW_HEIGHT as usize,
        },
        hit.rect
    );
}

pub(super) fn assert_scrolled_render(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    hit: &UiTreeHostActionHit,
) {
    let mut canvas = Canvas::new(
        SCROLLED_CANVAS_WIDTH,
        SCROLLED_VIEWPORT_WIDTH as usize,
        palette.background,
    );
    renderer.render(&mut canvas, root, area);
    assert_eq!(
        palette.selection,
        canvas.pixels()[hit.rect.y * canvas.width() + hit.rect.x]
    );
    assert_eq!(
        palette.background,
        canvas.pixels()[hit.rect.y.saturating_sub(1) * canvas.width() + hit.rect.x]
    );
}
