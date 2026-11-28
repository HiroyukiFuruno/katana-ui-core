use super::{
    Canvas, INDENT, NODE_GAP, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeRenderArea, UiTreeTextMetrics, dimension_px, draw_hover_background, has_absolute_child,
    is_outside_vertical_viewport, remaining_width,
};
use crate::raster_host::text::RichTextStyle;
use crate::raster_host::ui_tree_canvas_text::UiTreeTextRenderer;

impl UiTreeCanvasRenderer {
    pub(super) fn draw_accordion(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        if !self
            .typography
            .document_typography
            .has_fractional_baseline()
        {
            self.draw_legacy_accordion(canvas, node, x, y, area, palette);
            return;
        }
        let mut logical_y = *y as f32;
        self.draw_accordion_with_logical_cursor(canvas, node, x, &mut logical_y, area, palette);
        *y = logical_canvas_boundary(logical_y);
    }

    pub(in crate::raster_host) fn render_node_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let physical_y = logical_canvas_boundary(*logical_y);
        canvas.with_fractional_y_origin(*logical_y, physical_y, |canvas| {
            draw_hover_background(canvas, node, x, physical_y, area, palette);
        });
        match node.kind() {
            UiNodeKind::Text => {
                self.draw_text_with_logical_cursor(canvas, node, x, logical_y, area, palette)
            }
            UiNodeKind::Accordion => {
                self.draw_sized_accordion_with_logical_cursor(
                    canvas, node, x, logical_y, area, palette,
                );
            }
            UiNodeKind::Row => {
                self.draw_row_with_logical_cursor(canvas, node, x, logical_y, area, palette);
            }
            UiNodeKind::Stack if has_absolute_child(node) => {
                self.draw_overlay_stack_with_logical_cursor(
                    canvas, node, x, logical_y, area, palette,
                );
            }
            UiNodeKind::AlignCenter
            | UiNodeKind::AlignNode
            | UiNodeKind::Card
            | UiNodeKind::Column
            | UiNodeKind::List
            | UiNodeKind::Stack => {
                self.draw_container_with_logical_cursor(canvas, node, x, logical_y, area, palette);
            }
            _ => self
                .draw_integer_node_with_logical_cursor(canvas, node, x, logical_y, area, palette),
        }
    }

    fn draw_overlay_stack_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let logical_start = *logical_y;
        let physical_start = logical_canvas_boundary(logical_start);
        let mut physical_y = physical_start;
        canvas.with_fractional_y_origin(logical_start, physical_start, |canvas| {
            self.draw_overlay_stack(canvas, node, x, &mut physical_y, area, palette);
        });
        *logical_y += physical_y.saturating_sub(physical_start) as f32;
    }

    fn draw_text_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let requested_height = dimension_px(&node.props().common.height);
        let logical_start = *logical_y;
        let mut draw = |canvas: &mut Canvas| {
            UiTreeTextRenderer::draw_node_with_logical_cursor(
                canvas,
                self.text_context(palette),
                node,
                x,
                logical_y,
                area,
            );
        };
        if requested_height > 0 {
            canvas.with_clip_at_logical_y(
                x,
                logical_start,
                remaining_width(area, x),
                requested_height as f32,
                &mut draw,
            );
        } else {
            draw(canvas);
        }
    }

    fn draw_integer_node_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let physical_start = logical_canvas_boundary(*logical_y);
        let height = self.measured_scroll_node_height(node, self.text_context(palette), x, area);
        if is_outside_vertical_viewport(physical_start, height, area) {
            *logical_y += height as f32;
            return;
        }
        let mut physical_y = physical_start;
        canvas.with_fractional_y_origin(*logical_y, physical_start, |canvas| {
            self.render_node(canvas, node, x, &mut physical_y, area, palette);
        });
        *logical_y += physical_y.saturating_sub(physical_start) as f32;
    }

    pub(super) fn draw_accordion_with_logical_cursor(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let document_accordion = node.props().text.role == "html-accordion";
        let metrics = UiTreeTextMetrics::for_node_with_typography(node, self.typography);
        let physical_y = logical_canvas_boundary(*logical_y);
        let logical_label_y = accordion_label_origin(*logical_y, metrics.top_margin);
        let label = accordion_label(node, document_accordion);
        self.draw_accordion_label(
            canvas,
            &label,
            x,
            physical_y,
            logical_label_y,
            metrics,
            palette,
        );
        *logical_y += accordion_header_height(metrics);
        self.draw_accordion_children(
            canvas,
            node,
            x,
            logical_y,
            area,
            palette,
            document_accordion,
        );
    }

    fn draw_accordion_label(
        &self,
        canvas: &mut Canvas,
        label: &str,
        x: usize,
        physical_y: usize,
        logical_label_y: f32,
        metrics: UiTreeTextMetrics,
        palette: UiTreeCanvasPalette,
    ) {
        if let Some(baseline_from_line_box_top) = metrics.baseline_from_line_box_top {
            self.text.draw_signed_styled_in_line_box(
                canvas,
                label,
                x as isize,
                logical_label_y,
                metrics.line_box_height,
                baseline_from_line_box_top,
                RichTextStyle::new(metrics.font_size, palette.text),
            );
        } else {
            let integer_label_y = physical_y.saturating_add(metrics.top_margin);
            canvas.with_fractional_y_origin(logical_label_y, integer_label_y, |canvas| {
                self.text.draw(
                    canvas,
                    label,
                    x,
                    integer_label_y,
                    metrics.font_size,
                    palette.text,
                );
            });
        }
    }

    fn draw_accordion_children(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        logical_y: &mut f32,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        document_accordion: bool,
    ) {
        if !node.props().interaction.open {
            return;
        }
        let child_x = if document_accordion {
            x
        } else {
            x.saturating_add(INDENT)
        };
        for child in node.children() {
            self.render_node_with_logical_cursor(canvas, child, child_x, logical_y, area, palette);
        }
        if !document_accordion {
            *logical_y += NODE_GAP as f32;
        }
    }
}

fn accordion_label(node: &UiNode, document_accordion: bool) -> String {
    if document_accordion {
        node.props().label.clone()
    } else if node.props().interaction.open {
        format!("v {}", node.props().label)
    } else {
        format!("> {}", node.props().label)
    }
}

fn accordion_label_origin(logical_y: f32, top_margin: usize) -> f32 {
    logical_y + top_margin as f32
}

fn accordion_header_height(metrics: UiTreeTextMetrics) -> f32 {
    metrics
        .baseline_from_line_box_top
        .map_or(metrics.line_height as f32, |_| metrics.line_box_height)
}

fn logical_canvas_boundary(value: f32) -> usize {
    value.floor().max(0.0) as usize
}

#[cfg(test)]
mod tests {
    use super::{
        Canvas, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea,
    };
    use crate::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};
    use crate::render_model::{
        UiCommonProps, UiDimension, UiEdgeInsets, UiInteractionState, UiPosition, UiTextProps,
        UiVisualRole,
    };
    use crate::theme::ThemeSnapshot;

    const ACCORDION_CANVAS_WIDTH: usize = 240;
    const ACCORDION_CANVAS_HEIGHT: usize = 120;
    const ACCORDION_SCALE: f32 = 2.0;
    const INTEGRAL_ACCORDION_Y: f32 = 31.0;
    const FRACTIONAL_ACCORDION_Y: f32 = 31.5;
    const CONTAINER_CANVAS_WIDTH: usize = 180;
    const CONTAINER_CANVAS_HEIGHT: usize = 80;
    const CONTAINER_CONTENT_HEIGHT: u16 = 10;
    const CONTAINER_SAMPLE_X: usize = 100;
    const INTEGRAL_CONTAINER_ROW: usize = 62;
    const FRACTIONAL_CONTAINER_ROW: usize = 63;

    #[test]
    fn document_accordion_labels_keep_fractional_origins_until_scaled_paint() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::with_document_typography(
            theme,
            UiTreeDocumentTypography::new()
                .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
        );
        for role in ["html-accordion", "html-accordion-preview"] {
            assert_document_accordion_role(&renderer, palette, role);
        }
    }

    fn assert_document_accordion_role(
        renderer: &UiTreeCanvasRenderer,
        palette: UiTreeCanvasPalette,
        role: &str,
    ) {
        let node = UiNode::new(UiNodeKind::Accordion, "Document").text(UiTextProps {
            role: role.to_owned(),
            ..UiTextProps::default()
        });
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: ACCORDION_CANVAS_WIDTH,
            height: ACCORDION_CANVAS_HEIGHT,
            scroll_y: 0.0,
        };
        let mut integral_canvas = Canvas::new_scaled(
            ACCORDION_CANVAS_WIDTH,
            ACCORDION_CANVAS_HEIGHT,
            ACCORDION_SCALE,
            palette.background,
        );
        let mut integral_y = INTEGRAL_ACCORDION_Y;
        renderer.draw_accordion_with_logical_cursor(
            &mut integral_canvas,
            &node,
            0,
            &mut integral_y,
            area,
            palette,
        );
        let mut fractional_canvas = Canvas::new_scaled(
            ACCORDION_CANVAS_WIDTH,
            ACCORDION_CANVAS_HEIGHT,
            ACCORDION_SCALE,
            palette.background,
        );
        let mut fractional_y = FRACTIONAL_ACCORDION_Y;
        renderer.draw_accordion_with_logical_cursor(
            &mut fractional_canvas,
            &node,
            0,
            &mut fractional_y,
            area,
            palette,
        );
        assert_eq!(
            first_non_background_row(&integral_canvas, palette.background) + 1,
            first_non_background_row(&fractional_canvas, palette.background),
            "{role} label must retain its half-pixel logical origin at scale 2"
        );
    }

    #[test]
    fn ordinary_accordion_labels_keep_fractional_origins_until_scaled_paint() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let node = UiNode::new(UiNodeKind::Accordion, "Storybook");
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        };

        let mut integral_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut integral_y = 31.0;
        renderer.draw_accordion_with_logical_cursor(
            &mut integral_canvas,
            &node,
            0,
            &mut integral_y,
            area,
            palette,
        );
        let integral_top = first_non_background_row(&integral_canvas, palette.background);

        let mut fractional_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut fractional_y = 31.5;
        renderer.draw_accordion_with_logical_cursor(
            &mut fractional_canvas,
            &node,
            0,
            &mut fractional_y,
            area,
            palette,
        );
        let fractional_top = first_non_background_row(&fractional_canvas, palette.background);

        assert_eq!(integral_top + 1, fractional_top);
    }

    #[test]
    fn container_chrome_keeps_fractional_origin_until_scaled_paint() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let node = UiNode::new(UiNodeKind::Card, "Card")
            .height(UiDimension::px(CONTAINER_CONTENT_HEIGHT))
            .visual_role(UiVisualRole::HoverSurface);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: CONTAINER_CANVAS_WIDTH,
            height: CONTAINER_CANVAS_HEIGHT,
            scroll_y: 0.0,
        };
        let integral_canvas =
            render_container_at(&renderer, &node, area, palette, INTEGRAL_ACCORDION_Y);
        let fractional_canvas =
            render_container_at(&renderer, &node, area, palette, FRACTIONAL_ACCORDION_Y);

        assert_ne!(
            palette.background,
            integral_canvas.pixels()
                [INTEGRAL_CONTAINER_ROW * integral_canvas.width() + CONTAINER_SAMPLE_X],
            "the integral container hover surface starts on physical row 62"
        );
        assert_eq!(
            palette.background,
            fractional_canvas.pixels()
                [INTEGRAL_CONTAINER_ROW * fractional_canvas.width() + CONTAINER_SAMPLE_X],
            "a 31.5px container origin must not paint chrome on physical row 62"
        );
        assert_ne!(
            palette.background,
            fractional_canvas.pixels()
                [FRACTIONAL_CONTAINER_ROW * fractional_canvas.width() + CONTAINER_SAMPLE_X],
            "a 31.5px container origin must paint chrome on physical row 63"
        );
    }

    fn render_container_at(
        renderer: &UiTreeCanvasRenderer,
        node: &UiNode,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        y: f32,
    ) -> Canvas {
        let mut canvas = Canvas::new_scaled(
            CONTAINER_CANVAS_WIDTH,
            CONTAINER_CANVAS_HEIGHT,
            ACCORDION_SCALE,
            palette.background,
        );
        let mut logical_y = y;
        renderer.draw_container_with_logical_cursor(
            &mut canvas,
            node,
            0,
            &mut logical_y,
            area,
            palette,
        );
        canvas
    }

    #[test]
    fn fixed_height_container_clip_keeps_fractional_start_and_end_boundaries() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let node = UiNode::new(UiNodeKind::Card, "")
            .height(UiDimension::px(10))
            .child(UiNode::new(UiNodeKind::Button, "button").height(UiDimension::px(20)));
        let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
        let mut logical_y = 31.5;
        renderer.draw_container_with_logical_cursor(
            &mut canvas,
            &node,
            0,
            &mut logical_y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 180,
                height: 80,
                scroll_y: 0.0,
            },
            palette,
        );

        let width = canvas.width();
        let child_x = 32;
        assert_ne!(
            palette.selection,
            canvas.pixels()[62 * width + child_x],
            "the child must remain clipped before the physical fractional boundary"
        );
        assert_eq!(
            palette.selection,
            canvas.pixels()[63 * width + child_x],
            "the child must start on the physical fractional boundary"
        );
        assert_eq!(
            palette.selection,
            canvas.pixels()[82 * width + child_x],
            "the clip must retain the final physical row of a 10px region from 31.5px"
        );
        assert_ne!(
            palette.selection,
            canvas.pixels()[83 * width + child_x],
            "the child must be clipped after the 10px fractional region"
        );
    }

    #[test]
    fn fixed_labeled_padded_container_clips_label_and_children_at_its_fractional_bottom() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let node = UiNode::new(UiNodeKind::Card, "Card label")
            .common(
                UiCommonProps::default()
                    .height(UiDimension::px(10))
                    .padding(UiEdgeInsets::axis(UiDimension::px(3), UiDimension::px(2))),
            )
            .child(UiNode::new(UiNodeKind::Button, "child").height(UiDimension::px(20)));
        let mut canvas = Canvas::new_scaled(180, 80, 2.0, palette.background);
        let mut logical_y = 31.5;
        renderer.draw_container_with_logical_cursor(
            &mut canvas,
            &node,
            0,
            &mut logical_y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 180,
                height: 80,
                scroll_y: 0.0,
            },
            palette,
        );

        assert_eq!(41.5, logical_y);
        let physical_bottom = 83;
        assert!(
            canvas.pixels()[physical_bottom * canvas.width()..]
                .iter()
                .all(|pixel| *pixel == palette.background),
            "a fixed container's label, padding, and child must all remain below its fractional bottom clip"
        );
        assert_eq!(
            0,
            canvas.text_runs().len(),
            "a label extending beyond the 10px fixed container must not leave selectable bounds"
        );
        assert_eq!(
            None,
            canvas.copy_text_in_selection(Some((0, 63)), Some((100, physical_bottom))),
            "the clipped label must not be copied from an invisible selection range"
        );
    }

    #[test]
    fn auto_height_labeled_container_renders_label_without_fixed_clip() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let node = UiNode::new(UiNodeKind::Card, "Auto-height label");
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 180,
            height: 80,
            scroll_y: 0.0,
        };
        let mut canvas = Canvas::new(180, 80, palette.background);
        let mut logical_y = 0.0;

        renderer.draw_container_with_logical_cursor(
            &mut canvas,
            &node,
            0,
            &mut logical_y,
            area,
            palette,
        );

        assert!(logical_y > 0.0);
        assert!(
            canvas
                .pixels()
                .iter()
                .any(|pixel| *pixel != palette.background)
        );
    }

    #[test]
    fn nested_containers_preserve_fractional_child_extents() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::with_document_typography(
            theme,
            UiTreeDocumentTypography::new()
                .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
        );
        let column = UiNode::new(UiNodeKind::Column, "")
            .child(UiNode::new(UiNodeKind::Column, "").child(
                UiNode::new(UiNodeKind::Text, "first").text(UiTextProps {
                    role: "body".to_owned(),
                    ..UiTextProps::default()
                }),
            ))
            .child(UiNode::new(UiNodeKind::Column, "").child(
                UiNode::new(UiNodeKind::Text, "second").text(UiTextProps {
                    role: "body".to_owned(),
                    ..UiTextProps::default()
                }),
            ));
        let mut canvas = Canvas::new(240, 120, palette.background);
        let mut y = 0;
        renderer.draw_container(
            &mut canvas,
            &column,
            0,
            &mut y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 240,
                height: 120,
                scroll_y: 0.0,
            },
            palette,
        );

        assert_eq!(63, y);
    }

    #[test]
    fn logical_container_cursor_renders_fixed_and_hover_surface_children() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = UiTreeCanvasRenderer::new(theme);
        let root = UiNode::new(UiNodeKind::Column, "")
            .child(
                UiNode::new(UiNodeKind::Card, "Card")
                    .common(
                        UiCommonProps::default()
                            .height(UiDimension::px(40))
                            .padding(UiEdgeInsets::axis(UiDimension::px(3), UiDimension::px(2))),
                    )
                    .child(UiNode::new(UiNodeKind::Text, "clipped first"))
                    .child(UiNode::new(UiNodeKind::Text, "clipped second")),
            )
            .child(
                UiNode::new(UiNodeKind::Stack, "")
                    .visual_role(UiVisualRole::HoverSurface)
                    .child(UiNode::new(UiNodeKind::Text, "hover first"))
                    .child(UiNode::new(UiNodeKind::Text, "hover second")),
            );
        let mut canvas = Canvas::new(180, 120, palette.background);
        let mut y = 0;

        renderer.draw_container(
            &mut canvas,
            &root,
            0,
            &mut y,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 180,
                height: 120,
                scroll_y: 0.0,
            },
            palette,
        );

        assert_eq!(
            80, y,
            "a fixed-height child must advance its parent by its declared height"
        );
        assert!(
            canvas.pixels()[64 * canvas.width()] != palette.background,
            "an auto-height hover surface must paint after its children"
        );
    }

    #[test]
    fn logical_cursor_clips_fixed_text_accordion_and_row_to_declared_height() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = fractional_renderer(theme);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        };
        let fixed_nodes = [
            UiNode::new(UiNodeKind::Text, "fixed text").height(UiDimension::px(10)),
            UiNode::new(UiNodeKind::Accordion, "fixed accordion").height(UiDimension::px(10)),
            UiNode::new(UiNodeKind::Row, "")
                .height(UiDimension::px(10))
                .child(UiNode::new(UiNodeKind::Text, "row child")),
            UiNode::new(UiNodeKind::Stack, "")
                .visual_role(UiVisualRole::HoverSurface)
                .height(UiDimension::px(10))
                .child(UiNode::new(UiNodeKind::Text, "hover child")),
        ];

        for node in fixed_nodes {
            let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
            let mut logical_y = 31.5;
            renderer.render_node_with_logical_cursor(
                &mut canvas,
                &node,
                0,
                &mut logical_y,
                area,
                palette,
            );

            assert_eq!(
                41.5, logical_y,
                "fixed nodes must advance by their declared height without leaking child layout"
            );
        }
    }

    #[test]
    fn fixed_hover_surface_clip_margin_does_not_shift_following_button_bounds() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = fractional_renderer(theme);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        };
        let root = UiNode::new(UiNodeKind::Column, "")
            .child(
                UiNode::new(UiNodeKind::Stack, "")
                    .visual_role(UiVisualRole::HoverSurface)
                    .height(UiDimension::px(10))
                    .child(UiNode::new(UiNodeKind::Text, "hover child")),
            )
            .child(UiNode::new(UiNodeKind::Button, "following").height(UiDimension::px(10)));
        let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut logical_y = 0.5;

        renderer.render_node_with_logical_cursor(
            &mut canvas,
            &root,
            0,
            &mut logical_y,
            area,
            palette,
        );

        let width = canvas.width();
        assert_ne!(
            palette.selection,
            canvas.pixels()[20 * width],
            "the following button must not start before the declared hover height"
        );
        assert_eq!(
            palette.selection,
            canvas.pixels()[21 * width],
            "the following button must begin at the fixed hover surface boundary"
        );
        assert_eq!(20.5, logical_y);
    }

    #[test]
    fn logical_cursor_dispatches_absolute_stack_and_skips_outside_integer_node() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = fractional_renderer(theme);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 20,
            scroll_y: 0.0,
        };
        assert_absolute_overlay_cursor(&renderer, area, palette);
        assert_outside_cursor_is_not_painted(&renderer, area, palette);
    }

    fn assert_absolute_overlay_cursor(
        renderer: &UiTreeCanvasRenderer,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let overlay = UiNode::new(UiNodeKind::Stack, "")
            .height(UiDimension::px(20))
            .child(
                UiNode::new(UiNodeKind::Button, "overlay")
                    .height(UiDimension::px(20))
                    .position(UiPosition::Absolute),
            );
        let mut overlay_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut overlay_y = 31.5;
        renderer.render_node_with_logical_cursor(
            &mut overlay_canvas,
            &overlay,
            0,
            &mut overlay_y,
            area,
            palette,
        );
        assert_eq!(
            51.5, overlay_y,
            "absolute stack must consume its frame height"
        );
    }

    fn assert_outside_cursor_is_not_painted(
        renderer: &UiTreeCanvasRenderer,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let outside = UiNode::new(UiNodeKind::Button, "outside");
        let expected_height =
            renderer.measured_scroll_node_height(&outside, renderer.text_context(palette), 0, area)
                as f32;
        let mut outside_canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut outside_y = 40.5;
        renderer.render_node_with_logical_cursor(
            &mut outside_canvas,
            &outside,
            0,
            &mut outside_y,
            area,
            palette,
        );
        assert_eq!(40.5 + expected_height, outside_y);
        assert!(
            outside_canvas
                .pixels()
                .iter()
                .all(|pixel| *pixel == palette.background),
            "a node wholly outside the viewport must not paint"
        );
    }

    #[test]
    fn logical_cursor_renders_open_accordion_and_auto_height_hover_surface() {
        let theme = ThemeSnapshot::dark();
        let palette = UiTreeCanvasPalette::from_theme(&theme);
        let renderer = fractional_renderer(theme);
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 240,
            height: 120,
            scroll_y: 0.0,
        };
        let open = UiInteractionState {
            open: true,
            ..UiInteractionState::default()
        };
        let accordion = UiNode::new(UiNodeKind::Accordion, "open")
            .interaction(open)
            .child(UiNode::new(UiNodeKind::Text, "accordion child"));
        let hover_surface = UiNode::new(UiNodeKind::Stack, "")
            .visual_role(UiVisualRole::HoverSurface)
            .child(UiNode::new(UiNodeKind::Text, "hover child"));
        let root = UiNode::new(UiNodeKind::Column, "")
            .child(accordion)
            .child(hover_surface);
        let expected_height =
            renderer.measured_scroll_node_height(&root, renderer.text_context(palette), 0, area)
                as f32;
        let mut canvas = Canvas::new_scaled(240, 120, 2.0, palette.background);
        let mut logical_y = 0.5;
        renderer.render_node_with_logical_cursor(
            &mut canvas,
            &root,
            0,
            &mut logical_y,
            area,
            palette,
        );

        assert_eq!(0.5 + expected_height, logical_y);
        assert!(
            canvas.non_background_pixels(palette.background) > 0,
            "open accordion children and an auto-height hover surface must paint"
        );
    }

    fn fractional_renderer(theme: ThemeSnapshot) -> UiTreeCanvasRenderer {
        UiTreeCanvasRenderer::with_document_typography(
            theme,
            UiTreeDocumentTypography::new()
                .with_body_baseline(UiTreeTextRoleBaselineTypography::new(16.0, 31.5, 18.5)),
        )
    }

    fn first_non_background_row(canvas: &Canvas, background: u32) -> usize {
        canvas
            .pixels()
            .iter()
            .position(|pixel| *pixel != background)
            .map(|index| index / canvas.width())
            .expect("accordion label is drawn")
    }
}
