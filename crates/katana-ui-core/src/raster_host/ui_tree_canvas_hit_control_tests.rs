use super::*;

use crate::raster_host::ui_tree_canvas_hit_metrics::NODE_GAP;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;

use crate::test_assert::KucTestExpect;

use katana_ui_core::render_model::UiTextProps;

#[test]
fn collects_accordion_header_action_rect_with_kuc_cursor() {
    let root = UiNode::from(Accordion::new("Show details").child(Text::new("body")));

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 3,
            y: 5,
            width: 220,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert_eq!("ui.disclosure.toggle", hits[0].action.action_id);
    assert_eq!(UiCursor::Pointer, hits[0].cursor);
    assert_eq!(
        UiTreeHitRect {
            x: 3,
            y: 5,
            width: 220,
            height: 20,
        },
        hits[0].rect
    );
}

#[test]
fn open_accordion_collects_indented_and_html_aligned_child_hits() {
    for (role, expected_x) in [("", 19), ("html-accordion", 3)] {
        let root = UiNode::from(Accordion::new("Show details").open(true).child(
            UiNode::from(Text::new("body")).host_action(UiHostActionSpec::command("body", "Body")),
        ))
        .text(UiTextProps {
            role: role.to_string(),
            ..UiTextProps::default()
        });

        let hits = UiTreeHostActionHitCollector::collect(
            &root,
            UiTreeRenderArea {
                x: 3,
                y: 5,
                width: 220,
                height: 120,
                scroll_y: 0.0,
            },
        );

        assert!(
            hits.iter()
                .any(|hit| hit.action.action_id == "body" && hit.rect.x == expected_x),
            "{role}"
        );
    }
}

#[test]
fn collects_toggle_action_rect_from_rendered_switch_track() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let root = UiNode::from(Toggle::new("Dark").checked(true))
        .host_action(UiHostActionSpec::command("ui.toggle.dark", "Toggle dark"));
    let area = UiTreeRenderArea {
        x: 9,
        y: 13,
        width: 160,
        height: 80,
        scroll_y: 0.0,
    };
    let hits = UiTreeHostActionHitCollector::collect(&root, area);

    assert_eq!(1, hits.len());
    assert_eq!("ui.toggle.dark", hits[0].action.action_id);
    assert_eq!(UiCursor::Pointer, hits[0].cursor);
    assert_eq!(
        UiTreeHitRect {
            x: 9,
            y: 13,
            width: 48,
            height: 22,
        },
        hits[0].rect
    );

    let mut canvas = Canvas::new(120, 60, palette.background);
    UiTreeCanvasRenderer::new(theme).render(&mut canvas, &root, area);
    let track_center =
        (hits[0].rect.y + hits[0].rect.height / 2) * canvas.width() + hits[0].rect.x + 8;
    assert_eq!(palette.visual.accent, canvas.pixels()[track_center]);
}

#[path = "ui_tree_canvas_hit_control_tests/action_hit_uses.rs"]
mod action_hit_uses;
