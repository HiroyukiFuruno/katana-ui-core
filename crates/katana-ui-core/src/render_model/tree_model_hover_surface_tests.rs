#[path = "tree_model_hover_surface_tests/support.rs"]
mod support;

use crate::raster_host::{Canvas, UiTreeRenderArea, UiTreeSurfaceHost};
use crate::theme::ThemeSnapshot;
use support::{HoverAssertions, HoverFixtures};

#[test]
fn hover_surface_keeps_fractional_document_text_and_following_hits_in_place() {
    let host = HoverFixtures::fractional_host();
    let normal = HoverFixtures::document_tree(false);
    let hovered = HoverFixtures::document_tree(true);

    HoverAssertions::assert_hover_keeps_document_hits(&host, &normal, &hovered);
    HoverAssertions::assert_following_pixels_are_unchanged(&host, &normal, &hovered);
}

#[test]
fn hover_surface_matches_the_fractional_document_hit_at_both_scales() {
    let host = HoverFixtures::fractional_host();
    let normal = HoverFixtures::fractional_hover_background_tree(false);
    let hovered = HoverFixtures::fractional_hover_background_tree(true);
    let area = HoverFixtures::area();
    let hits = host.document_node_hits(hovered.root(), area);
    let hit = HoverFixtures::node_rect(&hits, "target");
    assert_eq!(31, hit.y);

    let observed = [1, 2].map(|scale| {
        let mut normal_canvas = Canvas::new_scaled(area.width, area.height, scale as f32, 0);
        let mut hovered_canvas = Canvas::new_scaled(area.width, area.height, scale as f32, 0);
        host.render(&mut normal_canvas, normal.root(), area);
        host.render(&mut hovered_canvas, hovered.root(), area);

        let width = normal_canvas.width();
        (0..normal_canvas.height())
            .filter(|y| {
                let rightmost_pixel = y * width + width - 1;
                normal_canvas.pixels()[rightmost_pixel] != hovered_canvas.pixels()[rightmost_pixel]
            })
            .collect::<Vec<_>>()
    });
    for (scale, rows) in [1, 2].into_iter().zip(observed) {
        assert_eq!(
            Some(&(hit.y * scale)),
            rows.first(),
            "hover start at {scale}x"
        );
        assert!(
            rows.iter().all(|y| *y < (hit.y + hit.height) * scale),
            "hover background extends below the hit at {scale}x"
        );
    }
}

#[test]
fn hover_surface_keeps_legacy_text_and_following_hits_in_place() {
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    HoverAssertions::assert_hover_keeps_document_hits(
        &host,
        &HoverFixtures::legacy_tree(false),
        &HoverFixtures::legacy_tree(true),
    );
}

#[test]
fn hover_surface_keeps_scrolled_document_hits_in_place() {
    let host = HoverFixtures::fractional_host();
    let normal = HoverFixtures::scroll_tree(false);
    let hovered = HoverFixtures::scroll_tree(true);

    HoverAssertions::assert_hover_keeps_document_hits(&host, &normal, &hovered);
}

#[test]
fn hover_surface_keeps_explicit_scrolled_text_and_following_hits_in_place() {
    let host = HoverFixtures::fractional_host();
    let normal = HoverFixtures::explicit_scroll_tree(false);
    let hovered = HoverFixtures::explicit_scroll_tree(true);

    HoverAssertions::assert_hover_keeps_document_hits(&host, &normal, &hovered);
}

#[test]
fn hover_surface_keeps_padded_explicit_text_advance_and_following_pixels_in_place() {
    for (top, bottom) in [(3, 0), (0, 5), (3, 5)] {
        HoverAssertions::assert_padded_explicit_hover_surface(
            &UiTreeSurfaceHost::new(ThemeSnapshot::dark()),
            top,
            bottom,
        );
        HoverAssertions::assert_padded_explicit_hover_surface(
            &HoverFixtures::fractional_host(),
            top,
            bottom,
        );
    }
}

#[test]
fn hover_paint_area_is_independent_from_public_hits_and_viewport_clip() {
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    let normal = HoverFixtures::paint_area_tree(false);
    let hovered = HoverFixtures::paint_area_tree(true);
    HoverAssertions::assert_paint_area_keeps_hits(&host, &normal, &hovered);
    HoverAssertions::assert_paint_area_extends_natural_hit(&host, &normal, &hovered);
    HoverAssertions::assert_paint_area_respects_clip(&host, &normal, &hovered);
}

#[test]
fn hover_paint_area_preserves_hits_with_nonzero_scroll() {
    let host = UiTreeSurfaceHost::new(ThemeSnapshot::dark());
    let normal = HoverFixtures::paint_area_tree(false);
    let hovered = HoverFixtures::paint_area_tree(true);
    let scrolled = UiTreeRenderArea {
        scroll_y: 4.5,
        ..HoverFixtures::area()
    };
    let normal_hits = host.document_node_hits(normal.root(), scrolled);
    let hovered_hits = host.document_node_hits(hovered.root(), scrolled);

    assert_eq!(
        HoverFixtures::node_rect(&normal_hits, "target"),
        HoverFixtures::node_rect(&hovered_hits, "target")
    );
    assert_eq!(
        HoverFixtures::node_rect(&normal_hits, "following"),
        HoverFixtures::node_rect(&hovered_hits, "following")
    );
}
