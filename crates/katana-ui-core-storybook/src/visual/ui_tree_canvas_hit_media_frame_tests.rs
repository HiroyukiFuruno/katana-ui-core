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
fn media_frame_image_surface_emits_rendered_image_hit_for_semantic_viewer_target() {
    let frame = ImageSurface::from_rgba(
        "surface",
        "surface",
        OVERLAY_IMAGE_WIDTH,
        OVERLAY_IMAGE_HEIGHT,
        OPAQUE_GREEN.repeat((OVERLAY_IMAGE_WIDTH * OVERLAY_IMAGE_HEIGHT) as usize),
    )
    .kuc_expect("image surface should be valid");
    let root = UiNode::from(frame)
        .visual_role(UiVisualRole::MediaFrame)
        .height(UiDimension::Px(OVERLAY_MEDIA_HEIGHT));
    let common = root
        .props()
        .common
        .clone()
        .semantic_node_id("viewer-diagram-node");
    let root = root.common(common);
    assert_overlay_does_not_expand_semantic_hit(&root);
}

fn assert_overlay_does_not_expand_semantic_hit(root: &UiNode) {
    let hits = UiTreeHostActionHitCollector::collect_node_hits_with_renderers(
        root,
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

    let hit = hits
        .iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "viewer-diagram-node")
        })
        .kuc_expect("media frame semantic node hit");
    assert_eq!(6, hit.rect.x);
    assert_eq!(19, hit.rect.y);
    assert_eq!(4, hit.rect.width);
    assert_eq!(2, hit.rect.height);
}

#[test]
fn media_frame_centers_image_and_places_overlay_controls_on_frame_right_edge() {
    let root = top_right_overlay_root();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 1000,
        height: 160,
        scroll_y: 0.0,
    };
    let hits = UiTreeHostActionHitCollector::collect(&root, area);
    let node_hits = UiTreeHostActionHitCollector::collect_node_hits_with_renderers(
        &root,
        area,
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "code"),
        UiTreeDocumentTypography::default(),
    );

    let image_hit = node_hits
        .iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "viewer-diagram-node")
        })
        .kuc_expect("media frame semantic node hit");
    assert_eq!(
        300, image_hit.rect.x,
        "diagram image must be centered in the full media frame width"
    );
    assert_eq!(
        972, hits[0].rect.x,
        "diagram overlay controls must attach to the full media frame right edge, not the image edge"
    );
    assert!(
        hits[0].rect.x > image_hit.rect.x + image_hit.rect.width,
        "control should live at the frame right edge outside a narrow centered image"
    );
}

fn top_right_overlay_root() -> UiNode {
    let frame = ImageSurface::from_rgba(
        "surface",
        "surface",
        WIDE_IMAGE_WIDTH,
        WIDE_IMAGE_HEIGHT,
        OPAQUE_GREEN.repeat((WIDE_IMAGE_WIDTH * WIDE_IMAGE_HEIGHT) as usize),
    )
    .kuc_expect("image surface should be valid");
    let image = UiNode::from(frame)
        .visual_role(UiVisualRole::MediaFrame)
        .height(UiDimension::Px(WIDE_MEDIA_HEIGHT));
    let root = UiNode::from(
        Stack::new().child(image).child(
            UiNode::from(Button::new("Zoom"))
                .width(UiDimension::px(WIDE_OVERLAY_CONTROL_SIZE))
                .height(UiDimension::px(WIDE_OVERLAY_CONTROL_SIZE))
                .host_action(UiHostActionSpec::surface_control("ui.surface.zoom", "Zoom"))
                .position(UiPosition::Absolute)
                .margin(top_right_overlay_margin())
                .z_index(UiZIndex::value(2)),
        ),
    )
    .height(UiDimension::Px(WIDE_MEDIA_HEIGHT));
    let common = root
        .props()
        .common
        .clone()
        .semantic_node_id("viewer-diagram-node");
    root.common(common)
}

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
