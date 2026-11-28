#![cfg(feature = "raster-host")]

#[path = "support/raster_card_issue.rs"]
mod support;

use katana_ui_core::raster_host::UiTreeCanvasRenderer;
use katana_ui_core::render_model::UiHostActionPayload;
use katana_ui_core::theme::ThemeSnapshot;
use support::{
    ACTION_ID, BACKGROUND, CHILD_ID, CardSpec, RAW_VALUE, area, changed_pixels, filled_card,
    first_difference, logical_pixel, paint, plain_card, scrolled_card,
};

#[test]
fn card_surface_changes_pixels_without_relying_on_border_or_radius() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            let plain = plain_card(CardSpec::new(216, 96).padding(8));
            let filled = filled_card(CardSpec::new(216, 96).padding(8));
            assert_surface_difference(&renderer, &plain, &filled, scale, "surface");
        }
    }
}

#[test]
fn card_border_radius_and_hover_are_independently_effective() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            assert_border_radius_and_hover(&renderer, scale);
        }
    }
}

#[test]
fn card_dimensions_padding_and_disabled_state_preserve_contracts() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            assert_dimensions_and_padding(&renderer, scale);
            let plain = plain_card(CardSpec::new(216, 96).padding(20).disabled());
            let disabled = filled_card(CardSpec::new(216, 96).padding(20).border(2, 12).disabled());
            assert_surface_difference(&renderer, &plain, &disabled, scale, "disabled");
        }
    }
}

#[test]
fn scrolled_card_keeps_raw_value_stable_id_and_typed_action_with_clipped_hits() {
    for theme in [ThemeSnapshot::light(), ThemeSnapshot::dark()] {
        let renderer = UiTreeCanvasRenderer::new(theme);
        for scale in [1.0, 2.0] {
            let root = scrolled_card(filled_card(
                CardSpec::new(216, 96).padding(12).border(2, 12).hovered(),
            ));
            assert_eq!(
                RAW_VALUE,
                root.children()[0].children()[0].props().interaction.value
            );
            assert_eq!(CHILD_ID, root.children()[0].children()[0].id().as_str());
            assert_clipped_action_contract(&renderer, &root, scale);
        }
    }
}

fn assert_surface_difference(
    renderer: &UiTreeCanvasRenderer,
    plain: &katana_ui_core::render_model::UiNode,
    styled: &katana_ui_core::render_model::UiNode,
    scale: f32,
    requirement: &str,
) {
    let plain_canvas = paint(renderer, plain, scale);
    let styled_canvas = paint(renderer, styled, scale);
    assert!(styled_canvas.non_background_pixels(BACKGROUND) > 0);
    assert!(
        changed_pixels(&plain_canvas, &styled_canvas) > 0,
        "{requirement} at scale {scale} must affect Card raster pixels"
    );
}

fn assert_border_radius_and_hover(renderer: &UiTreeCanvasRenderer, scale: f32) {
    let borderless = filled_card(CardSpec::new(216, 96).padding(8));
    let square = filled_card(CardSpec::new(216, 96).padding(8).border(2, 0));
    let rounded = filled_card(CardSpec::new(216, 96).padding(8).border(2, 12));
    let hovered = filled_card(CardSpec::new(216, 96).padding(8).border(2, 12).hovered());
    let borderless_canvas = paint(renderer, &borderless, scale);
    let square_canvas = paint(renderer, &square, scale);
    let rounded_canvas = paint(renderer, &rounded, scale);
    assert!(changed_pixels(&borderless_canvas, &square_canvas) > 0);
    let point = first_difference(&square_canvas, &rounded_canvas).expect("radius difference");
    let corner_limit = (24.0 * square_canvas.scale_factor()).round() as usize;
    assert!(point.0 < corner_limit && point.1 < corner_limit);
    assert_ne!(
        square_canvas.pixels()[point.1 * square_canvas.width() + point.0],
        rounded_canvas.pixels()[point.1 * rounded_canvas.width() + point.0],
        "radius must change physical pixel at {point:?}"
    );
    assert_eq!(
        logical_pixel(&square_canvas, 24, 0),
        logical_pixel(&rounded_canvas, 24, 0)
    );
    assert!(changed_pixels(&square_canvas, &rounded_canvas) > 0);
    assert!(changed_pixels(&rounded_canvas, &paint(renderer, &hovered, scale)) > 0);
}

fn assert_dimensions_and_padding(renderer: &UiTreeCanvasRenderer, scale: f32) {
    let compact = filled_card(CardSpec::new(160, 72).padding(4).border(2, 12));
    let padded = filled_card(CardSpec::new(160, 72).padding(20).border(2, 12));
    let expanded = filled_card(CardSpec::new(216, 96).padding(4).border(2, 12));
    let compact_hit = child_hit(renderer, &compact);
    let padded_hit = child_hit(renderer, &padded);
    assert!(padded_hit.rect.x > compact_hit.rect.x);
    assert!(padded_hit.rect.y > compact_hit.rect.y);
    assert_eq!(compact_hit.rect.width, padded_hit.rect.width);
    assert_eq!(
        logical_pixel(&paint(renderer, &compact, scale), 188, 20),
        BACKGROUND
    );
    assert_ne!(
        logical_pixel(&paint(renderer, &expanded, scale), 188, 20),
        BACKGROUND
    );
    assert_eq!(
        logical_pixel(&paint(renderer, &compact, scale), 20, 84),
        BACKGROUND
    );
    assert_ne!(
        logical_pixel(&paint(renderer, &expanded, scale), 20, 84),
        BACKGROUND
    );
}

fn assert_clipped_action_contract(
    renderer: &UiTreeCanvasRenderer,
    root: &katana_ui_core::render_model::UiNode,
    scale: f32,
) {
    let child = child_hit(renderer, root);
    let action = renderer
        .viewport_host_action_hit_rects(root, area())
        .into_iter()
        .find(|hit| hit.action.action_id == ACTION_ID)
        .expect("visible card action hit");
    let task_action = renderer
        .viewport_host_action_hit_rects(root, area())
        .into_iter()
        .find(|hit| {
            matches!(
                hit.action.typed_payload,
                UiHostActionPayload::TaskControl(_)
            )
        })
        .expect("visible typed task action hit");
    assert_eq!(child.rect, action.rect);
    assert_eq!(child.rect, task_action.rect);
    assert!(child.rect.y + child.rect.height <= area().height);
    assert!(child.rect.x + child.rect.width <= area().width);
    assert!(paint(renderer, root, scale).non_background_pixels(BACKGROUND) > 0);
    assert!(matches!(
        task_action.action.typed_payload,
        UiHostActionPayload::TaskControl(ref payload)
            if payload.node_id == "issue-161-row" && payload.row_index == 7
    ));
}

fn child_hit(
    renderer: &UiTreeCanvasRenderer,
    root: &katana_ui_core::render_model::UiNode,
) -> katana_ui_core::raster_host::UiTreeNodeHit {
    renderer
        .viewport_node_hit_rects(root, area())
        .into_iter()
        .find(|hit| hit.node_id.as_str() == CHILD_ID)
        .expect("visible Card child hit")
}
