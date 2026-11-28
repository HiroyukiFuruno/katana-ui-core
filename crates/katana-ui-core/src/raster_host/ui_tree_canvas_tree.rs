use super::canvas::Canvas;
use super::text::TextRenderer;
use super::ui_tree_canvas_hover::UiTreeCanvasHover;
use super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::ui_tree_canvas_tree_parts as parts;
use super::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::render_model::{UiNode, UiTreeLineStyle, UiTreeNodeProps};

const DOTTED_LINE_PERIOD: usize = 4;
const DASHED_LINE_PERIOD: usize = 8;
const DASHED_LINE_VISIBLE_LENGTH: usize = 5;

pub(super) struct UiTreeViewRenderer;

impl UiTreeViewRenderer {
    pub(super) fn draw(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        Self::draw_label(canvas, text, node, x, y, palette);
        for tree_node in &node.props().tree.nodes {
            if y.saturating_add(parts::ROW_HEIGHT) > area.y.saturating_add(area.height) {
                *y = area.y.saturating_add(area.height);
                break;
            }
            Self::draw_row(canvas, text, node, tree_node, x, *y, area, palette);
            *y = y.saturating_add(parts::ROW_HEIGHT);
        }
        *y = y.saturating_add(parts::NODE_GAP);
    }

    fn draw_label(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        palette: UiTreeCanvasPalette,
    ) {
        if !node.props().label.trim().is_empty() {
            text.draw(
                canvas,
                &node.props().label,
                x,
                *y,
                parts::TEXT_SIZE,
                palette.text,
            );
            *y = y.saturating_add(parts::ROW_HEIGHT);
        }
    }

    fn draw_row(
        canvas: &mut Canvas,
        text: &TextRenderer,
        node: &UiNode,
        tree_node: &UiTreeNodeProps,
        x: usize,
        y: usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let row_width = parts::row_background_width(area.width, area.x, x);
        let hovered = tree_node.id == node.props().tree.hovered_id;
        Self::draw_indent_lines(canvas, node, tree_node.depth, x, y, palette.muted_border);
        if hovered {
            canvas.fill_rect(x, y, row_width, parts::ROW_HEIGHT, palette.hover_background);
        }
        if tree_node.selected || tree_node.active {
            canvas.fill_rect(x, y, row_width, parts::ROW_HEIGHT, palette.selection);
        }
        if hovered {
            UiTreeCanvasHover::draw_border(
                canvas,
                &node.props().tree.row_hover_border,
                x,
                y,
                row_width,
                parts::ROW_HEIGHT,
                palette,
            );
        }
        let label_x = Self::draw_row_affordance(canvas, node, tree_node, x, y, palette);
        text.draw(
            canvas,
            &tree_node.label,
            label_x,
            y,
            parts::TEXT_SIZE,
            palette.text,
        );
    }

    fn draw_row_affordance(
        canvas: &mut Canvas,
        node: &UiNode,
        tree_node: &UiTreeNodeProps,
        x: usize,
        y: usize,
        palette: UiTreeCanvasPalette,
    ) -> usize {
        if !node.props().tree.icons_visible {
            return parts::label_x(x, tree_node.depth, false);
        }
        parts::draw_affordance(
            canvas,
            tree_node.kind,
            tree_node.expanded,
            &node.props().tree.directory_icon,
            Self::file_icon(node, &tree_node.icon),
            parts::content_x(x, tree_node.depth),
            y,
            palette.text,
        );
        parts::label_x(x, tree_node.depth, true)
    }

    fn file_icon<'a>(node: &'a UiNode, icon: &'a str) -> &'a str {
        if icon.trim().is_empty() {
            return node.props().tree.file_icon.as_str();
        }
        icon
    }

    fn draw_indent_lines(
        canvas: &mut Canvas,
        node: &UiNode,
        depth: usize,
        x: usize,
        y: usize,
        color: u32,
    ) {
        if !node.props().tree.line_display || depth == 0 {
            return;
        }
        let width = usize::from(node.props().tree.line_width).max(1);
        for level in 0..depth {
            Self::draw_vertical_line(
                canvas,
                parts::line_x(x, level),
                y,
                width,
                parts::ROW_HEIGHT,
                node.props().tree.line_style,
                color,
            );
        }
    }

    fn draw_vertical_line(
        canvas: &mut Canvas,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        style: UiTreeLineStyle,
        color: u32,
    ) {
        for offset in 0..height {
            if !Self::line_pixel_visible(style, offset) {
                continue;
            }
            canvas.fill_rect(x, y.saturating_add(offset), width, 1, color);
        }
    }

    fn line_pixel_visible(style: UiTreeLineStyle, offset: usize) -> bool {
        match style {
            UiTreeLineStyle::Solid => true,
            UiTreeLineStyle::Dotted => offset.is_multiple_of(DOTTED_LINE_PERIOD),
            UiTreeLineStyle::Dashed => offset % DASHED_LINE_PERIOD < DASHED_LINE_VISIBLE_LENGTH,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dotted_and_dashed_line_visibility_cover_visible_and_gap_pixels() {
        assert!(UiTreeViewRenderer::line_pixel_visible(
            UiTreeLineStyle::Dotted,
            4
        ));
        assert!(!UiTreeViewRenderer::line_pixel_visible(
            UiTreeLineStyle::Dotted,
            3
        ));
        assert!(UiTreeViewRenderer::line_pixel_visible(
            UiTreeLineStyle::Dashed,
            4
        ));
        assert!(!UiTreeViewRenderer::line_pixel_visible(
            UiTreeLineStyle::Dashed,
            5
        ));

        let mut canvas = Canvas::new(8, 12, 0);
        UiTreeViewRenderer::draw_vertical_line(
            &mut canvas,
            2,
            0,
            1,
            12,
            UiTreeLineStyle::Dotted,
            0xffffff,
        );
        assert_eq!(0xffffff, canvas.pixels()[2]);
        assert_eq!(0, canvas.pixels()[8 + 2]);
    }
}
