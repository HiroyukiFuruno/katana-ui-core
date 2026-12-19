use super::*;

use crate::test_assert::KucTestExpect;

use crate::visual::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;

const SEMANTIC_HIT_AREA_WIDTH: usize = 16;

const SEMANTIC_HIT_AREA_HEIGHT: usize = 42;

const OVERLAY_IMAGE_WIDTH: u32 = 4;

const OVERLAY_IMAGE_HEIGHT: u32 = 2;

const OPAQUE_GREEN: [u8; 4] = [0, 255, 0, 255];

const OVERLAY_MEDIA_HEIGHT: u16 = 40;

const OVERLAY_CONTROL_SIZE: u16 = 4;

const OVERLAY_CONTROL_Z_INDEX: i32 = 2;

const WIDE_IMAGE_WIDTH: u32 = 400;

const WIDE_IMAGE_HEIGHT: u32 = 80;

const WIDE_MEDIA_HEIGHT: u16 = 120;

const WIDE_OVERLAY_CONTROL_SIZE: u16 = 20;

#[test]
fn absolute_overlay_controls_do_not_expand_parent_semantic_node_hit() {
    let root = bottom_right_overlay_root();
    let hits = UiTreeHostActionHitCollector::collect_node_hits_with_renderers(
        &root,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: SEMANTIC_HIT_AREA_WIDTH,
            height: SEMANTIC_HIT_AREA_HEIGHT,
            scroll_y: 0.0,
        },
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "code"),
        UiTreeDocumentTypography::default(),
    );

    let semantic_hits = hits
        .iter()
        .filter(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "viewer-diagram-node")
        })
        .collect::<Vec<_>>();

    assert_eq!(1, semantic_hits.len());
    assert_eq!(6, semantic_hits[0].rect.x);
    assert_eq!(4, semantic_hits[0].rect.width);
}

fn bottom_right_overlay_root() -> UiNode {
    let frame = ImageSurface::from_rgba(
        "surface",
        "surface",
        OVERLAY_IMAGE_WIDTH,
        OVERLAY_IMAGE_HEIGHT,
        OPAQUE_GREEN.repeat((OVERLAY_IMAGE_WIDTH * OVERLAY_IMAGE_HEIGHT) as usize),
    )
    .kuc_expect("image surface should be valid");
    let image = UiNode::from(frame)
        .visual_role(UiVisualRole::MediaFrame)
        .height(UiDimension::Px(OVERLAY_MEDIA_HEIGHT));
    let root = UiNode::from(
        Stack::new().child(image).child(
            UiNode::from(Button::new("Zoom"))
                .width(UiDimension::px(OVERLAY_CONTROL_SIZE))
                .height(UiDimension::px(OVERLAY_CONTROL_SIZE))
                .host_action(UiHostActionSpec::surface_control("ui.surface.zoom", "Zoom"))
                .position(UiPosition::Absolute)
                .margin(bottom_right_overlay_margin())
                .z_index(UiZIndex::value(OVERLAY_CONTROL_Z_INDEX)),
        ),
    )
    .height(UiDimension::Px(OVERLAY_MEDIA_HEIGHT));
    let common = root
        .props()
        .common
        .clone()
        .semantic_node_id("viewer-diagram-node");
    root.common(common)
}

#[path = "ui_tree_canvas_hit_media_frame_tests/overlay_frame_hit.rs"]
mod overlay_frame_hit;
