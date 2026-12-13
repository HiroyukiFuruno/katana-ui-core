use super::fixtures::{HOVER_PAINT_HEIGHT, HoverFixtures, VIEWPORT_CLIP_HEIGHT};
use crate::raster_host::{Canvas, UiTreeSurfaceHost};
use crate::render_model::UiDimension;
use crate::render_model::{UiEdgeInsets, UiTree};

pub(crate) struct HoverAssertions;

impl HoverAssertions {
    pub(crate) fn assert_padded_explicit_hover_surface(
        host: &UiTreeSurfaceHost,
        top: u16,
        bottom: u16,
    ) {
        let normal = HoverFixtures::padded_explicit_tree(false, top, bottom);
        let hovered = HoverFixtures::padded_explicit_tree(true, top, bottom);

        Self::assert_hover_keeps_document_hits(host, &normal, &hovered);
        Self::assert_following_pixels_are_unchanged(host, &normal, &hovered);
        let wrapper = &hovered.root().children()[0];
        assert_eq!(UiEdgeInsets::default(), wrapper.props().common.padding);
        assert_eq!(
            UiEdgeInsets {
                top: UiDimension::px(top),
                bottom: UiDimension::px(bottom),
                ..UiEdgeInsets::default()
            },
            wrapper.children()[0].props().common.padding
        );
    }

    pub(crate) fn assert_hover_keeps_document_hits(
        host: &UiTreeSurfaceHost,
        normal: &UiTree,
        hovered: &UiTree,
    ) {
        let normal_nodes = host.document_node_hits(normal.root(), HoverFixtures::area());
        let hovered_nodes = host.document_node_hits(hovered.root(), HoverFixtures::area());
        let normal_actions = host.document_host_action_hits(normal.root(), HoverFixtures::area());
        let hovered_actions = host.document_host_action_hits(hovered.root(), HoverFixtures::area());

        assert_eq!(
            HoverFixtures::node_rect(&normal_nodes, "target"),
            HoverFixtures::node_rect(&hovered_nodes, "target"),
            "the child text keeps its logical document hit"
        );
        assert_eq!(
            HoverFixtures::node_rect(&normal_nodes, "following"),
            HoverFixtures::node_rect(&hovered_nodes, "following"),
            "the wrapper must not advance the following document node"
        );
        assert_eq!(
            HoverFixtures::action_rect(&normal_actions, "following"),
            HoverFixtures::action_rect(&hovered_actions, "following"),
            "the wrapper must not advance the following host action"
        );
    }

    pub(crate) fn assert_following_pixels_are_unchanged(
        host: &UiTreeSurfaceHost,
        normal: &UiTree,
        hovered: &UiTree,
    ) {
        let following = HoverFixtures::node_rect(
            &host.document_node_hits(normal.root(), HoverFixtures::area()),
            "following",
        );
        let mut normal_canvas =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);
        let mut hovered_canvas =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);

        host.render(&mut normal_canvas, normal.root(), HoverFixtures::area());
        host.render(&mut hovered_canvas, hovered.root(), HoverFixtures::area());

        for y in following.y..following.y.saturating_add(following.height) {
            for x in following.x..following.x.saturating_add(following.width) {
                assert_eq!(
                    normal_canvas.pixels()[y * super::fixtures::AREA_WIDTH + x],
                    hovered_canvas.pixels()[y * super::fixtures::AREA_WIDTH + x],
                    "hover must not shift following glyphs"
                );
            }
        }
    }

    pub(crate) fn assert_paint_area_keeps_hits(
        host: &UiTreeSurfaceHost,
        normal: &UiTree,
        hovered: &UiTree,
    ) {
        let normal_hits = host.document_node_hits(normal.root(), HoverFixtures::area());
        let hovered_hits = host.document_node_hits(hovered.root(), HoverFixtures::area());
        assert_eq!(
            HoverFixtures::node_rect(&normal_hits, "target"),
            HoverFixtures::node_rect(&hovered_hits, "target")
        );
        assert_eq!(
            HoverFixtures::node_rect(&normal_hits, "following"),
            HoverFixtures::node_rect(&hovered_hits, "following")
        );
    }

    pub(crate) fn assert_paint_area_extends_natural_hit(
        host: &UiTreeSurfaceHost,
        normal: &UiTree,
        hovered: &UiTree,
    ) {
        let target = HoverFixtures::node_rect(
            &host.document_node_hits(normal.root(), HoverFixtures::area()),
            "target",
        );
        let mut normal_canvas =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);
        let mut hovered_canvas =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);
        host.render(&mut normal_canvas, normal.root(), HoverFixtures::area());
        host.render(&mut hovered_canvas, hovered.root(), HoverFixtures::area());

        let extended_difference = (target.y..target.y.saturating_add(HOVER_PAINT_HEIGHT as usize))
            .flat_map(|y| (target.x..target.x.saturating_add(target.width)).map(move |x| (x, y)))
            .any(|(x, y)| {
                normal_canvas.pixels()[y * super::fixtures::AREA_WIDTH + x]
                    != hovered_canvas.pixels()[y * super::fixtures::AREA_WIDTH + x]
                    && y >= target.y.saturating_add(target.height)
            });
        assert!(
            extended_difference,
            "hover paint height must extend beyond the natural hit height"
        );
    }

    pub(crate) fn assert_paint_area_respects_clip(
        host: &UiTreeSurfaceHost,
        normal: &UiTree,
        hovered: &UiTree,
    ) {
        let clipped_area = crate::raster_host::UiTreeRenderArea {
            height: VIEWPORT_CLIP_HEIGHT,
            ..HoverFixtures::area()
        };
        let mut clipped_normal =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);
        let mut clipped_hovered =
            Canvas::new(super::fixtures::AREA_WIDTH, super::fixtures::AREA_HEIGHT, 0);
        host.render(&mut clipped_normal, normal.root(), clipped_area);
        host.render(&mut clipped_hovered, hovered.root(), clipped_area);
        for (index, (normal_pixel, hovered_pixel)) in clipped_normal
            .pixels()
            .iter()
            .zip(clipped_hovered.pixels())
            .enumerate()
        {
            if normal_pixel != hovered_pixel {
                assert!(
                    index / super::fixtures::AREA_WIDTH < clipped_area.height,
                    "hover paint must respect viewport clip"
                );
            }
        }
    }
}
