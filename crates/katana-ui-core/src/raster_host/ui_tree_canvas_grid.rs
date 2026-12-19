use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas::UiTreeCanvasRenderer;

use super::ui_tree_canvas_grid_border::{UiTreeGridBorderRenderer, parse_color};

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiGridCell, UiNode, UiRect};

#[path = "ui_tree_canvas_grid_lines.rs"]
mod grid_lines;

use grid_lines::GridLines;

const GRID_LINE_HEIGHT_RATIO: f32 = 1.45;

#[path = "ui_tree_canvas_grid_text.rs"]
mod grid_text;

use grid_text::CELL_TEXT_INSET_PX;

pub(super) struct UiTreeGridRenderer;

impl UiTreeCanvasRenderer {
    fn grid_text_renderer(&self, role: &str) -> &TextRenderer {
        match role {
            "document-body" => &self.document_text,
            "document-export-body" => &self.export_text,
            "code" | "document-code" => &self.code_text,
            _ => &self.text,
        }
    }

    /// Measures the lines rendered for the cell's outer width, before viewport clipping.
    #[must_use]
    pub fn grid_cell_line_count(
        &self,
        text: &str,
        appearance: &katana_ui_core::render_model::UiGridCellAppearance,
        width: usize,
    ) -> usize {
        if !appearance.wrap_text {
            return text
                .replace("\r\n", "\n")
                .replace('\r', "\n")
                .split('\n')
                .count();
        }
        grid_text::lines(
            self.grid_text_renderer(&appearance.font_role),
            text,
            appearance,
            width,
        )
        .len()
    }
}

#[derive(Clone, Copy)]
struct PositionedRect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

impl PositionedRect {
    fn clip(self, canvas: &mut Canvas, mut draw: impl FnMut(&mut Canvas)) {
        canvas.with_clip(self.x, self.y, self.width, self.height, &mut draw);
    }
}

fn positioned_rect(rect: UiRect, origin_x: usize, origin_y: usize) -> Option<PositionedRect> {
    let x = signed_position(origin_x, rect.x)?;
    let y = signed_position(origin_y, rect.y)?;
    Some(PositionedRect {
        x,
        y,
        width: usize::try_from(rect.width).ok()?,
        height: usize::try_from(rect.height).ok()?,
    })
}

fn signed_position(origin: usize, offset: i32) -> Option<usize> {
    i64::try_from(origin)
        .ok()?
        .saturating_add(i64::from(offset))
        .try_into()
        .ok()
}

#[cfg(test)]
#[path = "ui_tree_canvas_grid/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_grid/draw_cell.rs"]
mod draw_cell;
