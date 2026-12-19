use super::*;

const RGBA_PIXEL_BYTES: usize = 4;

#[test]
fn public_api_composes_context_menu_plan_fill() {
    assert_pixel(
        ArtifactPaintPlanRef::ContextMenu(&context_menu_plan(
            ContextMenuPaintOperationKind::Fill {
                bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
                color_rgba: [110, 120, 130, 140],
            },
        )),
        [110, 120, 130, 140],
        "context menu fill composes",
    );
}

#[test]
fn public_api_composes_context_menu_plan_texture() {
    assert_pixel(
        ArtifactPaintPlanRef::ContextMenu(&context_menu_plan(
            ContextMenuPaintOperationKind::Texture {
                bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
                texture: ContextMenuPaintTexture {
                    identity: "context-menu-texture".to_owned(),
                    width: 1,
                    height: 1,
                    rgba_pixels: vec![110, 120, 130, 255],
                },
            },
        )),
        [110, 120, 130, 255],
        "context menu texture composes",
    );
}

#[test]
fn public_api_composes_tab_strip_plan_texture() {
    assert_pixel(
        ArtifactPaintPlanRef::TabStrip(&tab_strip_plan(TabStripPaintOperationKind::Texture {
            bounds: UiRect::new(CANVAS_X, CANVAS_Y, ONE_PIXEL, ONE_PIXEL),
            texture: TabStripPaintTexture {
                identity: "tab-strip-texture".to_owned(),
                width: 1,
                height: 1,
                rgba_pixels: vec![130, 140, 150, 255],
            },
        })),
        [130, 140, 150, 255],
        "tab strip texture composes",
    );
}

#[path = "components/api_composes_plan.rs"]
mod api_composes_plan;
use api_composes_plan::assert_pixel;
