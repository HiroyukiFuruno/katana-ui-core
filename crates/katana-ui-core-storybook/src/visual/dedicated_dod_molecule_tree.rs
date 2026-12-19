use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Rect};

use super::dedicated_dod_metrics as m;

use super::dedicated_dod_molecule_tree_lines::{
    TreeGuideLayout, TreeLineOptions, TreeRowLayout, draw_indent_guides,
};

use super::dedicated_dod_molecule_tree_parts as parts;

use super::palette::VisualPalette;

use super::text::TextRenderer;

use katana_ui_core::molecule::{FileTree, FileTreeItem, FileTreeState};

use katana_ui_core::render_model::{UiNode, UiTreeNodeKind, UiTreeNodeProps, UiTreeProps};

const VISIBLE_TREE_ROWS: usize = 3;

const DEFAULT_TREE_SELECTED_ID: &str = "katana/a.md";

const NESTED_TREE_SELECTED_ID: &str = "katana/nested/b.md";

const PROJECTED_SCROLL_WINDOW_ID: &str = "storybook.projected-scroll-window";

pub(super) struct TreeViewRenderState<'a> {
    pub(super) scroll_offset_y: u32,
    pub(super) selected_id: &'a str,
    pub(super) focused_id: &'a str,
    pub(super) keyboard_committed: bool,
}

fn draw_tree_row(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    node: &UiTreeNodeProps,
    layout: TreeRowLayout,
    line_options: TreeLineOptions<'_>,
    focused_id: &str,
    keyboard_committed: bool,
) {
    let row_y = layout.y + parts::TREE_PANEL_Y + m::PX_6 + layout.visual_index * parts::ROW_HEIGHT;
    let row_center_y = row_y + m::PX_8;
    let disclosure_x = layout.x + parts::DISCLOSURE_X + node.depth * parts::INDENT_STEP;
    let marker_x = layout.x + parts::NODE_ICON_X + node.depth * parts::INDENT_STEP;
    draw_row_selection(canvas, palette, node, layout, row_y, keyboard_committed);
    draw_row_focus(canvas, palette, node, layout, row_y, focused_id);
    draw_row_disclosure(canvas, palette, node, disclosure_x, row_y);
    if line_options.visible {
        draw_indent_guides(
            canvas,
            palette,
            TreeGuideLayout {
                node,
                rows: line_options.rows,
                row_index: layout.index,
                row_center_y,
                row_y,
                x: layout.x,
                style: line_options.style,
                width: line_options.width,
                draw_horizontal_connector: matches!(node.kind, UiTreeNodeKind::Directory),
            },
        );
    }
    draw_row_marker(canvas, line_options.icons_visible, node, marker_x, row_y);
    text.draw(
        canvas,
        &node.label,
        row_label_x(layout.x, node.depth, line_options.icons_visible),
        row_y + m::PX_2,
        m::FONT_8,
        palette.text,
    );
}

fn draw_row_focus(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    node: &UiTreeNodeProps,
    layout: TreeRowLayout,
    row_y: usize,
    focused_id: &str,
) {
    if node.id == focused_id {
        common::outline(
            canvas,
            palette,
            Rect::new(
                layout.x + parts::TREE_PANEL_X + m::PX_1,
                row_y - m::PX_3,
                parts::TREE_PANEL_WIDTH - m::PX_2,
                parts::ROW_HEIGHT + m::PX_2,
            ),
        );
    }
}

fn draw_row_disclosure(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    node: &UiTreeNodeProps,
    disclosure_x: usize,
    row_y: usize,
) {
    if matches!(node.kind, UiTreeNodeKind::Directory) {
        parts::draw_disclosure(canvas, palette.muted, disclosure_x, row_y, node.expanded);
    }
}

fn draw_row_marker(
    canvas: &mut Canvas,
    icons_visible: bool,
    node: &UiTreeNodeProps,
    x: usize,
    y: usize,
) {
    if icons_visible && matches!(node.kind, UiTreeNodeKind::Directory) {
        parts::branch_marker(canvas, x, y);
    } else if icons_visible {
        parts::leaf_marker(canvas, x, y);
    }
}

fn row_label_x(origin_x: usize, depth: usize, icons_visible: bool) -> usize {
    let base_x = if icons_visible {
        parts::LABEL_X
    } else {
        parts::NODE_ICON_X
    };
    origin_x + base_x + depth * parts::INDENT_STEP
}

#[cfg(test)]
#[path = "dedicated_dod_molecule_tree/tests.rs"]
mod tests;

#[path = "dedicated_dod_molecule_tree/tree_draw.rs"]
mod tree_draw;
use tree_draw::draw_row_selection;
pub(super) use tree_draw::tree_view;
