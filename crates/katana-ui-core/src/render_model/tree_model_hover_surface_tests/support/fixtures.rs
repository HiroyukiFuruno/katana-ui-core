use crate::atom::{Spacer, Text};
use crate::raster_host::{
    UiTreeDocumentTypography, UiTreeRenderArea, UiTreeSurfaceHost, UiTreeTextRoleBaselineTypography,
};
use crate::render_model::{
    UiDimension, UiEdgeInsets, UiHostActionSpec, UiNode, UiNodeId, UiNodeKind, UiScrollAreaProps,
    UiTree,
};
use crate::test_assert::KucTestExpect;
use crate::theme::ThemeSnapshot;

pub(crate) const AREA_WIDTH: usize = 160;
pub(crate) const AREA_HEIGHT: usize = 96;
pub(crate) const VIEWPORT_CLIP_HEIGHT: usize = 36;
const TEXT_CLIP_HEIGHT: u16 = 32;
const HEADING_FONT_SIZE: f32 = 20.0;
const HEADING_BASELINE: f32 = 20.0;
const BODY_FONT_SIZE: f32 = 14.0;
const BODY_BASELINE: f32 = 16.0;
const FRACTIONAL_LINE_BOX: f32 = 31.5;
const SCROLL_OFFSET: u32 = 2;
const SCROLL_VIEWPORT_HEIGHT: u32 = 64;
const PAINT_LEFT_MARGIN: u16 = 12;
pub(crate) const HOVER_PAINT_HEIGHT: u16 = 43;

pub(crate) struct HoverFixtures;

impl HoverFixtures {
    pub(crate) fn fractional_host() -> UiTreeSurfaceHost {
        UiTreeSurfaceHost::with_document_typography(
            ThemeSnapshot::dark(),
            UiTreeDocumentTypography::new()
                .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(
                    HEADING_FONT_SIZE,
                    FRACTIONAL_LINE_BOX,
                    HEADING_BASELINE,
                ))
                .with_body_baseline(UiTreeTextRoleBaselineTypography::new(
                    BODY_FONT_SIZE,
                    FRACTIONAL_LINE_BOX,
                    BODY_BASELINE,
                )),
        )
    }

    pub(crate) fn document_tree(hovered: bool) -> UiTree {
        Self::hover_tree(
            UiNode::new(UiNodeKind::Column, "")
                .child(UiNode::from(Text::new("Heading").text_role("heading-1")))
                .child(Self::target_text("paragraph"))
                .child(Self::following_text()),
            hovered,
        )
    }

    pub(crate) fn legacy_tree(hovered: bool) -> UiTree {
        Self::hover_tree(
            UiNode::new(UiNodeKind::Column, "")
                .child(Self::target_text("body"))
                .child(Self::following_text()),
            hovered,
        )
    }

    pub(crate) fn fractional_hover_background_tree(hovered: bool) -> UiTree {
        Self::hover_tree(
            UiNode::new(UiNodeKind::Column, "")
                .child(Text::new("Leading").text_role("body"))
                .child(Self::target_text("body")),
            hovered,
        )
    }

    pub(crate) fn paint_area_tree(hovered: bool) -> UiTree {
        Self::hover_tree(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    Self::target_text("body")
                        .margin(UiEdgeInsets {
                            left: UiDimension::px(PAINT_LEFT_MARGIN),
                            ..UiEdgeInsets::default()
                        })
                        .hover_paint_height(HOVER_PAINT_HEIGHT),
                )
                .child(Self::following_text()),
            hovered,
        )
    }

    pub(crate) fn padded_explicit_tree(hovered: bool, top: u16, bottom: u16) -> UiTree {
        Self::hover_tree(
            UiNode::new(UiNodeKind::Column, "")
                .child(
                    Self::target_text("body").common(
                        crate::render_model::UiCommonProps::default()
                            .height(UiDimension::px(TEXT_CLIP_HEIGHT))
                            .padding(UiEdgeInsets {
                                top: UiDimension::px(top),
                                bottom: UiDimension::px(bottom),
                                ..UiEdgeInsets::default()
                            }),
                    ),
                )
                .child(Self::following_text()),
            hovered,
        )
    }

    pub(crate) fn scroll_tree(hovered: bool) -> UiTree {
        Self::scroll_tree_with_target(hovered, Self::scroll_target_text())
    }

    pub(crate) fn explicit_scroll_tree(hovered: bool) -> UiTree {
        Self::scroll_tree_with_target(hovered, Self::target_text("paragraph"))
    }

    fn scroll_tree_with_target(hovered: bool, target: UiNode) -> UiTree {
        let content = UiNode::new(UiNodeKind::Column, "")
            .child(target)
            .child(Self::following_text())
            .child(UiNode::from(Spacer::new("")).height(UiDimension::px(SCROLL_OFFSET as u16)));
        Self::hover_tree(
            UiNode::new(UiNodeKind::ScrollArea, "")
                .scroll_area(UiScrollAreaProps {
                    offset_y: SCROLL_OFFSET,
                    viewport_width: AREA_WIDTH as u32,
                    viewport_height: SCROLL_VIEWPORT_HEIGHT,
                    content_width: AREA_WIDTH as u32,
                    content_height: SCROLL_VIEWPORT_HEIGHT + SCROLL_OFFSET,
                    ..UiScrollAreaProps::default()
                })
                .child(content),
            hovered,
        )
    }

    fn hover_tree(root: UiNode, hovered: bool) -> UiTree {
        let tree = UiTree::new(root);
        if hovered {
            tree.with_hover_surface_for_node_id(Some(&UiNodeId::new("target")))
        } else {
            tree
        }
    }

    fn target_text(role: &str) -> UiNode {
        UiNode::from(Text::new("Target").text_role(role))
            .height(UiDimension::px(TEXT_CLIP_HEIGHT))
            .stable_node_id(UiNodeId::new("target"))
            .host_action(UiHostActionSpec::command("target", "Target"))
    }

    fn scroll_target_text() -> UiNode {
        UiNode::from(Text::new("Target").text_role("paragraph"))
            .stable_node_id(UiNodeId::new("target"))
            .host_action(UiHostActionSpec::command("target", "Target"))
    }

    fn following_text() -> UiNode {
        UiNode::from(Text::new("Following").text_role("paragraph"))
            .stable_node_id(UiNodeId::new("following"))
            .host_action(UiHostActionSpec::command("following", "Following"))
    }

    pub(crate) fn area() -> UiTreeRenderArea {
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: AREA_WIDTH,
            height: AREA_HEIGHT,
            scroll_y: 0.0,
        }
    }

    pub(crate) fn node_rect(
        hits: &[crate::raster_host::UiTreeNodeHit],
        node_id: &str,
    ) -> crate::raster_host::UiTreeHitRect {
        hits.iter()
            .find(|hit| hit.node_id.as_str() == node_id)
            .kuc_expect("document node hit")
            .rect
    }

    pub(crate) fn action_rect(
        hits: &[crate::raster_host::UiTreeHostActionHit],
        action_id: &str,
    ) -> crate::raster_host::UiTreeHitRect {
        hits.iter()
            .find(|hit| hit.action.action_id == action_id)
            .kuc_expect("document host action hit")
            .rect
    }
}
