const DOCUMENT_FONT_SIZE: f32 = 14.0;
const DOCUMENT_FONT_WEIGHT: u16 = 400;
const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;
const COLOR_CHANNEL_MASK: u32 = 255;
const COLOR_CHANNEL_MAX: u8 = 255;
use super::list::list_marker_center_y;
use super::{
    DIAGRAM_CONTROL_SPACER_Y_OFFSET, UiTreeDocumentTypography, UiTreeTextMetrics,
    UiTreeTextRoleRenderer, html_alignment_origin_offset,
};
use crate::visual::canvas::Canvas;
use crate::visual::ui_tree_canvas_palette::UiTreeCanvasPalette;
use crate::visual::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::atom::Text;
use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTextProps};
use katana_ui_core::theme::{ColorToken, FontFamily, FontToken, ThemeSnapshot};

#[test]
fn list_marker_center_uses_scaled_document_line_middle() {
    let node: UiNode = Text::new("  ").text_role("list-marker").into();
    let compact = UiTreeTextMetrics::for_node_with_typography(&node, compact_typography());
    let full = UiTreeTextMetrics::for_node(&node);

    assert_eq!(11, list_marker_center_y(0, compact));
    assert_eq!(17, list_marker_center_y(0, full));
}

fn compact_typography() -> UiTreeDocumentTypography {
    let mut theme = ThemeSnapshot::dark();
    theme.fonts.push(FontToken {
        name: "document-body".to_string(),
        family: FontFamily::Proportional,
        size: DOCUMENT_FONT_SIZE,
        weight: DOCUMENT_FONT_WEIGHT,
    });
    UiTreeDocumentTypography::from_theme(&theme)
}

#[test]
fn alert_body_text_starts_under_icon_column_like_katana_preview() {
    let node = UiNode::new(UiNodeKind::Text, "Tip\nbody").text(UiTextProps {
        role: "alert".to_string(),
        ..UiTextProps::default()
    });
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 200,
        height: 120,
        scroll_y: 0.0,
    };

    assert_eq!(66, UiTreeTextRoleRenderer::line_x(&node, 8, 8, area, 0, 0));
    assert_eq!(36, UiTreeTextRoleRenderer::line_x(&node, 8, 8, area, 0, 1));
    assert!(UiTreeTextRoleRenderer::line_bold(&node, 0));
    assert!(!UiTreeTextRoleRenderer::line_bold(&node, 1));
}

#[test]
fn markdown_preview_heading_roles_use_heading_size_without_font_weight() {
    for role in [
        "heading",
        "heading-2",
        "heading-2-long",
        "heading-3",
        "heading-html-centered",
        "heading-2-html-centered",
        "heading-3-html-centered",
    ] {
        let node = UiNode::new(UiNodeKind::Text, "KatanA Heading").text(UiTextProps {
            role: role.to_string(),
            ..UiTextProps::default()
        });

        assert!(
            !UiTreeTextRoleRenderer::line_bold(&node, 0),
            "{role} should match KatanA preview: egui strong changes color, not font weight"
        );
    }
}

#[test]
fn export_heading_roles_keep_bold_font_weight_for_surface_parity() {
    for role in ["heading-export", "heading-2-export", "heading-3-export"] {
        let node = UiNode::new(UiNodeKind::Text, "KatanA Heading").text(UiTextProps {
            role: role.to_string(),
            ..UiTextProps::default()
        });

        assert!(
            UiTreeTextRoleRenderer::line_bold(&node, 0),
            "{role} should render as bold for export surface headings"
        );
    }
}

#[test]
fn footnote_role_does_not_paint_background_or_rule() {
    let mut theme = ThemeSnapshot::dark();
    theme
        .colors
        .push(color_token("footnote-background", 0x243041));
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(180, 40, palette.background);
    let node = UiNode::new(UiNodeKind::Text, "1. footnote").text(UiTextProps {
        role: "footnote".to_string(),
        ..UiTextProps::default()
    });
    let metrics = UiTreeTextMetrics::for_node_with_typography(&node, compact_typography());
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 180,
        height: 40,
        scroll_y: 0.0,
    };

    UiTreeTextRoleRenderer::draw_background(&mut canvas, &node, 8, 4, area, palette, metrics);

    assert_eq!(0, canvas.non_background_pixels(palette.background));
}

#[test]
fn media_pending_and_diagram_spacer_paint_their_contract_colors() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: 80,
        height: 60,
        scroll_y: 0.0,
    };

    let pending = text_role_node("media-pending");
    let pending_metrics = UiTreeTextMetrics::for_node(&pending);
    let mut pending_canvas = Canvas::new(80, 60, palette.background);
    UiTreeTextRoleRenderer::draw_background(
        &mut pending_canvas,
        &pending,
        4,
        3,
        area,
        palette,
        pending_metrics,
    );
    assert_eq!(
        palette.pending_background,
        pending_canvas.pixels()[3 * 80 + 4]
    );

    let spacer = text_role_node("diagram-control-spacer");
    let spacer_metrics = UiTreeTextMetrics::for_node(&spacer);
    let mut spacer_canvas = Canvas::new(80, 60, palette.background);
    UiTreeTextRoleRenderer::draw_background(
        &mut spacer_canvas,
        &spacer,
        4,
        3,
        area,
        palette,
        spacer_metrics,
    );
    assert_eq!(
        palette.muted_border,
        spacer_canvas.pixels()[(3 + DIAGRAM_CONTROL_SPACER_Y_OFFSET) * 80 + 4]
    );
    assert_eq!(0, html_alignment_origin_offset("body"));
}

fn color_token(name: &str, rgb: u32) -> ColorToken {
    ColorToken {
        name: name.to_string(),
        rgba: [
            ((rgb >> RED_SHIFT) & COLOR_CHANNEL_MASK) as u8,
            ((rgb >> GREEN_SHIFT) & COLOR_CHANNEL_MASK) as u8,
            (rgb & COLOR_CHANNEL_MASK) as u8,
            COLOR_CHANNEL_MAX,
        ],
    }
}

fn text_role_node(role: &str) -> UiNode {
    UiNode::new(UiNodeKind::Text, role).text(UiTextProps {
        role: role.to_string(),
        ..UiTextProps::default()
    })
}
