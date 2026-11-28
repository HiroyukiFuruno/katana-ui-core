use super::*;
use crate::raster_host::ui_tree_canvas_types::UiTreeHostActionHit;
use crate::test_assert::KucTestExpect;

const OVERLAY_FRAME_HEIGHT: u16 = 180;
const OVERLAY_BUTTON_SIZE: u16 = 44;
const OVERLAY_CANVAS_WIDTH: usize = 200;
const OVERLAY_CANVAS_HEIGHT: usize = 220;
const MEDIA_BACKGROUND: u32 = 0x202428;

#[test]
fn absolute_controls_follow_explicit_button_dimensions_for_overlay_position() {
    let hits = overlay_hits(&overlay_root(false));
    assert_overlay_positions(&hits);
}

#[test]
fn absolute_overlay_icon_button_keeps_transparent_base_without_chrome() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let root = overlay_root(true);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: OVERLAY_CANVAS_WIDTH,
        height: OVERLAY_CANVAS_HEIGHT,
        scroll_y: 0.0,
    };
    let hits = overlay_hits(&root);
    let hit = hits
        .iter()
        .find(|it| it.action.action_id == "surface.overlay.primary")
        .kuc_expect("overlay control should be collected");

    assert_icon_button_is_transparent(theme, palette, &root, area, hit);
}

fn overlay_root(icon_only: bool) -> UiNode {
    let frame = ImageSurface::from_rgba("surface", "surface", 1, 1, vec![0x20, 0x24, 0x28, 0xff])
        .kuc_expect("image surface should be valid");
    let bottom = overlay_row(&["primary", "secondary"], false)
        .position(UiPosition::Absolute)
        .margin(bottom_right_overlay_margin())
        .z_index(UiZIndex::value(2));
    let top_actions = if icon_only {
        &["primary"][..]
    } else {
        &["tertiary", "quaternary"][..]
    };
    let top = overlay_row(top_actions, icon_only)
        .position(UiPosition::Absolute)
        .margin(top_right_overlay_margin())
        .z_index(UiZIndex::value(2));
    let stack = Stack::new()
        .child(
            UiNode::from(frame)
                .visual_role(UiVisualRole::MediaFrame)
                .height(UiDimension::Px(OVERLAY_FRAME_HEIGHT)),
        )
        .child(top);
    if icon_only {
        UiNode::from(stack).height(UiDimension::Px(OVERLAY_FRAME_HEIGHT))
    } else {
        UiNode::from(stack.child(bottom)).height(UiDimension::Px(OVERLAY_FRAME_HEIGHT))
    }
}

fn overlay_row(actions: &[&str], icon: bool) -> UiNode {
    let row = actions
        .iter()
        .enumerate()
        .fold(Row::new(), |row, (index, action)| {
            row.child(overlay_button(
                if icon && index == 0 { "F" } else { action },
                action,
                icon,
            ))
        });
    UiNode::from(row)
}

fn overlay_button(label: &str, action: &str, icon: bool) -> UiNode {
    let button = UiNode::from(Button::new(label))
        .width(UiDimension::Px(OVERLAY_BUTTON_SIZE))
        .height(UiDimension::Px(OVERLAY_BUTTON_SIZE))
        .host_action(UiHostActionSpec::command(
            format!("surface.overlay.{action}"),
            action,
        ));
    if icon {
        button.variant(UiVariant::Icon)
    } else {
        button
    }
}

fn overlay_hits(root: &UiNode) -> Vec<UiTreeHostActionHit> {
    UiTreeHostActionHitCollector::collect(
        root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: OVERLAY_CANVAS_WIDTH,
            height: OVERLAY_CANVAS_HEIGHT,
            scroll_y: 0.0,
        },
    )
}

fn assert_overlay_positions(hits: &[UiTreeHostActionHit]) {
    let bottom = hits
        .iter()
        .find(|it| it.action.action_id == "surface.overlay.primary")
        .kuc_expect("bottom overlay controls should be collected");
    let top = hits
        .iter()
        .find(|it| it.action.action_id == "surface.overlay.tertiary")
        .kuc_expect("top overlay controls should be collected");
    assert_eq!((104, 128), (bottom.rect.x, bottom.rect.y));
    assert_eq!((104, 8), (top.rect.x, top.rect.y));
}

fn assert_icon_button_is_transparent(
    theme: ThemeSnapshot,
    palette: UiTreeCanvasPalette,
    root: &UiNode,
    area: UiTreeRenderArea,
    hit: &UiTreeHostActionHit,
) {
    let mut canvas = Canvas::new(
        OVERLAY_CANVAS_WIDTH,
        OVERLAY_CANVAS_HEIGHT,
        MEDIA_BACKGROUND,
    );
    UiTreeCanvasRenderer::new(theme).render(&mut canvas, root, area);
    let top_left = canvas.pixels()[hit.rect.y * canvas.width() + hit.rect.x];
    let interior = canvas.pixels()[(hit.rect.y + 2) * canvas.width() + hit.rect.x + 2];
    assert_eq!(
        palette.background, top_left,
        "absolute overlay icon button border must inherit media frame background until hover"
    );
    assert_eq!(
        palette.background, interior,
        "absolute overlay button fill must stay transparent"
    );
}
